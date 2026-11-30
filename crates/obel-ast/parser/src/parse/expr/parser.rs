use {
    crate::parse::{BinaryOp, Expr, ExprLiteral, Name, UnaryOp},
    bumpalo::collections::Vec,
    lexer::{OperatorKind, SpanRange, Token, TokenKind, span},
    std::hint::unreachable_unchecked,
    tools::{SyntaxError, cursor::Cursor},
};

#[derive(Debug)]
pub struct Frame<'temp, 'a> {
    cursor: &'temp mut Cursor<'a>,
    stacks: Vec<'temp, FrameKind<'a>>,
    paren_depth: u32,
    bracket_depth: u32,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum FrameKind<'a> {
    ParenToken {
        open: u32,
    },
    BracketToken {
        before: Option<&'a Expr<'a>>,
        open: u32,
    },
    UnaryToken {
        kind: UnaryOp,
        span: SpanRange,
    },
    BinaryToken {
        kind: BinaryOp,
        span: SpanRange,
    },
    Value(Expr<'a>),
    Call(Expr<'a>),
}

impl<'temp, 'a> Frame<'temp, 'a> {
    #[inline(always)]
    pub fn new(cursor: &'temp mut Cursor<'a>) -> Self {
        let stacks = cursor.alloc_vec();
        Self {
            cursor,
            stacks,
            paren_depth: 0,
            bracket_depth: 0,
        }
    }

    #[inline]
    pub fn parse(mut self) -> Expr<'a> {
        let mut has_comma = false;
        let mut atom = loop {
            // First, consume expressions such as `!!!`,`(((` and `[[[`.
            self.consume_loop(|this, token| {
                this.push_if_unary(token)
                    || this.push_if_paren(token)
                    || this.push_if_bracket(None, token)
            });

            let token = self.cursor.next();

            let mut atom = if token.kind.is_punct_char(b')') && self.paren_depth != 0 {
                // On closed paren
                self.paren_depth -= 1;
                let (atom, _) = self.reduce_paren_token(token.span, std::mem::take(&mut has_comma));
                atom
            } else if self.bracket_depth != 0 && token.kind.is_punct_char(b']') {
                // On closed bracket
                self.bracket_depth -= 1;
                let (atom, _) = self.reduce_bracket_token(token.span, has_comma);
                atom
            } else {
                // Otherwise, take a atom.
                self.cursor.bump_to_token(token);
                let atom = self.atom();
                atom
            };

            let token = self.cursor.next();

            if token.kind.is_punct_char(b',') && self.paren_depth != 0 {
                // When a comma is encountered, pending unary expressions must be reduced first.
                // Otherwise, the incoming atom could be incorrectly processed before the unary chain
                // (e.g. `!!!foo,`). At this point, the stack may look like:
                // `[<Other FrameKind Variant Here>, <Maybe FrameKind::BinaryToken Here>, unary, unary, unary]`.
                atom = self.reduce_unary_token(atom);
                atom = self.reduce_binary_token(atom);
                self.push_atom(atom);
                has_comma = true;
                continue;
            }

            if token.kind.is_punct_char(b')') && self.paren_depth != 0 {
                //  The stack state is again the same as it is in the `,` case.
                atom = self.reduce_unary_token(atom);
                atom = self.reduce_binary_token(atom);
                self.push_atom(atom);
                self.cursor.bump_to_token(token);
                continue;
            }

            if token.kind.is_punct_char(b']') && self.bracket_depth != 0 {
                //  The stack state is again the same as it is in the `,` case.
                atom = self.reduce_unary_token(atom);
                atom = self.reduce_binary_token(atom);
                self.push_atom(atom);
                self.cursor.bump_to_token(token);
                continue;
            }

            if token.kind.is_punct_char(b'(') {
                has_comma = false; // Reset comma state for the new paren expression.

                // A paren expression following an atom represents a function call.
                // This applies regardless of the atom's form (e.g. `foo(`, `()(`, `[](`).
                self.stacks.push(FrameKind::Call(atom));
                self.push_paren(token.span.start());
                continue;
            }

            if token.kind.is_punct_char(b'[') {
                let atom = self.cursor.alloc(atom);
                self.push_bracket(Some(atom), token.span.start());
                continue;
            }

            if let Some(op) = BinaryOp::matches(self.cursor, token.kind) {
                // Once a binary operator is encountered after an atom (e.g. `foo +`),
                // any pending unary expressions preceding that atom must be reduced first.
                // These unary expressions belong to the current atom, not to the binary expression.
                //
                // Otherwise, an expression like `!foo + !foo` could incorrectly be interpreted
                // as `!(foo + !foo)` instead of `(!foo) + (!foo)`.
                // At this point, the stack may look like `[..., unary]`, where the pending
                // unary frame belongs to the currently resolved atom.
                atom = self.reduce_unary_token(atom);

                self.push_atom(atom);

                // Push the binary operator after the atom, resulting in:
                // `[..., atom, binary]`.
                self.push_binary(op, token.span);
                continue;
            }

            self.cursor.bump_to_token(token);
            break atom;
        };

        // For every remaining unclosed parens
        if self.paren_depth != 0 {
            let mut last_opening = atom.span().end();
            loop {
                self.push_atom(atom);
                let (next_atom, opening) = self.reduce_paren_token(atom.span(), has_comma);
                atom = next_atom;

                let span = span!(opening, last_opening);
                let error = SyntaxError::MissingClosingSuggested {
                    unclosed_mark: span,
                    expected_at: last_opening,
                    punct: b')',
                };
                last_opening = opening;
                self.cursor.error(error);
                self.paren_depth -= 1;
                if self.paren_depth == 0 {
                    break;
                }
            }

            // If there are any unclosed brackets,
            // we must complete the unary and binary operations
            // for that bracket in order to interpret them correctly.
            // If an expression like `[!(foo, barr` is not accepted as an unary,
            // the `reduce_bracket_token` side interprets the
            // `!` unary expression as an invalid unary.
            if self.bracket_depth != 0 {
                atom = self.reduce_unary_token(atom);
                atom = self.reduce_binary_token(atom);
            }
        }

        // For every remaining unclosed brackets
        if self.bracket_depth != 0 {
            let mut last_opening = atom.span().end();
            loop {
                self.push_atom(atom);
                let (next_atom, opening) = self.reduce_bracket_token(atom.span(), has_comma);
                atom = next_atom;
                // Report a missing closing bracket through the error callback.
                let span = span!(opening, last_opening);
                let error = SyntaxError::MissingClosingSuggested {
                    unclosed_mark: span,
                    expected_at: last_opening,
                    punct: b']',
                };

                last_opening = opening;
                self.cursor.error(error);
                self.bracket_depth -= 1;
                if self.bracket_depth == 0 {
                    break;
                }
            }
        }

        atom = self.reduce_unary_token(atom);
        atom = self.reduce_binary_token(atom);
        atom
    }

    #[inline(always)]
    fn atom(&mut self) -> Expr<'a> {
        let (mut atom, err_token) = if let Some(value) = ExprLiteral::parse(self.cursor) {
            (Expr::Literal(value), None)
        } else {
            let value = Name::parse(self.cursor);
            if let Some(err) = value.err_token() {
                (Expr::Err(err), Some(err))
            } else {
                (Expr::Named { value }, None)
            }
        };

        atom = self.parse_field_access(atom, err_token);
        atom
    }

    #[inline(always)]
    fn reduce_unary_token(&mut self, mut atom: Expr<'a>) -> Expr<'a> {
        while let Some(frame) = self.stacks.last() {
            match frame {
                FrameKind::UnaryToken { kind, span } => {
                    atom = Expr::Unary {
                        op: *kind,
                        span: *span,
                        expr: self.cursor.alloc(atom),
                    };
                    self.stacks.pop();
                }
                _ => break,
            }
        }
        atom
    }

    #[inline(always)]
    fn reduce_binary_token(&mut self, mut atom: Expr<'a>) -> Expr<'a> {
        let get_last_expr = |this: &mut Self| -> Option<Expr<'a>> {
            let frame = this.stacks.pop()?;
            let FrameKind::Value(left) = frame else {
                this.stacks.push(frame);
                return None;
            };
            Some(left)
        };

        loop {
            let Some(last) = self.stacks.last() else {
                break;
            };

            let (op, span) = match last {
                FrameKind::BinaryToken { kind: op, span } => (*op, *span),
                _ => break,
            };

            self.stacks.pop();

            let Some(left) = get_last_expr(self) else {
                self.push_binary(op, span);
                break;
            };

            atom = match left {
                Expr::Binary {
                    left,
                    right,
                    op: left_op,
                    span: left_span,
                } => {
                    let (_, left_right_p) = left_op.precedences();
                    let (right_left_p, _) = op.precedences();

                    if left_right_p < right_left_p {
                        // Incoming operator has higher precedence.
                        Expr::Binary {
                            left,
                            right: self.cursor.alloc(Expr::Binary {
                                left: right,
                                right: self.cursor.alloc(atom),
                                op,
                                span,
                            }),
                            op: left_op,
                            span: left_span,
                        }
                    } else {
                        // Previous binary expression is reduced first.
                        Expr::Binary {
                            left: self.cursor.alloc(Expr::Binary {
                                left,
                                right,
                                op: left_op,
                                span: left_span,
                            }),
                            right: self.cursor.alloc(atom),
                            op,
                            span,
                        }
                    }
                }
                _ => {
                    // left is a simple value. If atom is already a binary, decide
                    // reassociation by precedence (this is what was missing and caused
                    // 1 * 2 - 3 to become 1 * (2 - 3)).
                    if let Expr::Binary {
                        left: atom_left,
                        right: atom_right,
                        op: atom_op,
                        span: atom_span,
                    } = atom
                    {
                        let (_, op_right_p) = op.precedences();
                        let (atom_left_p, _) = atom_op.precedences();

                        if op_right_p > atom_left_p {
                            // Current operator binds tighter → reassociate leftwards:
                            // (left op atom_left) atom_op atom_right
                            Expr::Binary {
                                left: self.cursor.alloc(Expr::Binary {
                                    left: self.cursor.alloc(left),
                                    right: atom_left,
                                    op,
                                    span,
                                }),
                                right: atom_right,
                                op: atom_op,
                                span: atom_span,
                            }
                        } else {
                            // Atom's operator binds tighter (or equal in the other direction)
                            Expr::Binary {
                                left: self.cursor.alloc(left),
                                right: self.cursor.alloc(Expr::Binary {
                                    left: atom_left,
                                    right: atom_right,
                                    op: atom_op,
                                    span: atom_span,
                                }),
                                op,
                                span,
                            }
                        }
                    } else {
                        Expr::Binary {
                            left: self.cursor.alloc(left),
                            right: self.cursor.alloc(atom),
                            op,
                            span,
                        }
                    }
                }
            }
        }

        atom
    }

    #[inline(always)]
    fn reduce_paren_token(&mut self, mut span: SpanRange, has_comma: bool) -> (Expr<'a>, u32) {
        let mut items = self.cursor.alloc_vec();

        let end = self.stacks.len();
        let mut start = end;

        while !matches!(self.stacks[start - 1], FrameKind::ParenToken { .. }) {
            start -= 1;
        }

        let FrameKind::ParenToken { open } = self.stacks[start - 1] else {
            // SAFETY: `parse` method guarantees that the stack contains at least one `ParenToken`.
            unsafe { unreachable_unchecked() }
        };

        span.set_start(open);

        for index in start..end {
            let frame = self.stacks[index];
            match frame {
                FrameKind::Value(atom) => items.push(atom),
                FrameKind::Call(atom) => {
                    err_incomplete_callee(self.cursor, atom.span());
                    items.push(atom);
                }
                FrameKind::UnaryToken { span, .. } => {
                    err_incomplete_unary(self.cursor, span);
                }
                FrameKind::BinaryToken { kind, span } => {
                    err_incomplete_binary(self.cursor, kind, span);
                }
                FrameKind::BracketToken { open, .. } => {
                    // If a bracket token reaches this point, the stack has the following structure:
                    // `[paren, bracket]`.
                    // Since `reduce_paren_token` is called when `)` is encountered,
                    // any bracket remaining on the stack must still be unclosed.
                    // Similarly, `reduce_bracket_token` is called when `]` is encountered,
                    // so a bracket reaching this point must have a missing closing delimiter.
                    self.bracket_depth -= 1;

                    err_incomplete_bracket(self.cursor, span!(open, open));
                }
                FrameKind::ParenToken { .. } => unsafe { unreachable_unchecked() },
            }
        }

        self.stacks.truncate(start - 1);

        let tuple_or_group = |mut items: Vec<'a, Expr<'a>>| -> Expr<'a> {
            let len = items.len();

            if has_comma || len != 1 {
                Expr::Tuple {
                    items: self.cursor.alloc(items),
                    span,
                }
            } else {
                Expr::Group {
                    item: unsafe { self.cursor.alloc(items.pop().unwrap_unchecked()) },
                    span,
                }
            }
        };

        let mut atom = match self.stacks.pop() {
            Some(FrameKind::Call(mut atom)) => {
                atom = Expr::Call {
                    callee: self.cursor.alloc(atom),
                    args: self.cursor.alloc(items),

                    span,
                };
                atom
            }
            Some(frame) => {
                self.stacks.push(frame);
                tuple_or_group(items)
            }
            None => tuple_or_group(items),
        };

        atom = self.parse_field_access(atom, None);
        (atom, open)
    }

    #[inline(always)]
    fn reduce_bracket_token(&mut self, mut span: SpanRange, has_comma: bool) -> (Expr<'a>, u32) {
        // Before processing a closing bracket, all unclosed parentheses
        // opened after that bracket must be reduced first.
        // For example, consider an expression like `[((((foo, barr]`.
        // A stack state such as `[..., bracket, paren, atom, atom]` indicates
        // that multiple `FrameKind::Value` entries have accumulated above the bracket frame.
        let mut paren_count = 0;

        for ele in self.stacks.iter().rev() {
            match ele {
                FrameKind::BracketToken { .. } => break,
                FrameKind::ParenToken { .. } => {
                    paren_count += 1;
                }
                _ => {
                    // Continue scanning until a parenthesis or bracket is found,
                    // as unary or binary operations may belong to the parenthesized expression.
                    continue;
                }
            }
        }

        while paren_count != 0 {
            let (mut atom, opening) = self.reduce_paren_token(span, has_comma);
            err_incomplete_paren(self.cursor, span!(opening, opening));

            // After reducing a parenthesized expression, unreduced unary or binary operations
            // may still belong to that expression.
            // In this case, the stack may look like:
            // `[..., bracket, binary, unary, paren]`.
            atom = self.reduce_unary_token(atom);
            atom = self.reduce_binary_token(atom);
            self.push_atom(atom);
            self.paren_depth -= 1;
            paren_count -= 1;
        }

        let mut index = None;

        loop {
            // Safe: `parse` guarantees that the stack contains at least one `BracketToken`.
            let frame = unsafe { self.stacks.pop().unwrap_unchecked() };

            match frame {
                FrameKind::Value(atom) => {
                    // Once this data is received, a `BracketToken` is guaranteed.
                    // Multiple values are only added if `parent_depth != 0`.
                    index = Some(self.cursor.alloc(atom));
                }
                FrameKind::Call(atom) => {
                    err_incomplete_callee(self.cursor, atom.span());
                    index = Some(self.cursor.alloc(atom));
                }
                FrameKind::UnaryToken { span, .. } => {
                    err_incomplete_unary(self.cursor, span);
                    continue;
                }
                FrameKind::BinaryToken { kind, span } => {
                    err_incomplete_binary(self.cursor, kind, span);
                    continue;
                }
                FrameKind::BracketToken { before, open } => {
                    span.set_start(open);
                    let mut atom = Expr::IndexAccess {
                        span,
                        target: before,
                        index,
                    };

                    atom = self.parse_field_access(atom, None);
                    break (atom, open);
                }

                FrameKind::ParenToken { .. } => {
                    // SAFETY: All paren tokens consumed in the previous `paren_count != 0` loop.
                    unsafe { unreachable_unchecked() }
                }
            }
        }
    }

    #[inline(always)]
    fn parse_field_access(&mut self, mut atom: Expr<'a>, mut err_token: Option<Token>) -> Expr<'a> {
        let early_return = |this: &mut Self, mut atom: Expr<'a>, target_variant| -> Expr<'a> {
            this.cursor.bump(1);
            let offset = this.cursor.lexer().last_offset();

            atom = Expr::EarlyReturn {
                span: span!(offset, offset),
                base: this.cursor.alloc(atom),
                target_variant,
            };
            atom
        };

        loop {
            let token = if let Some(token) = err_token {
                let is_punct = |ch: u8| token.kind.is_punct_char(ch);

                let opens_group = is_punct(b'(') || is_punct(b'[');
                let inside_paren_group =
                    self.paren_depth != 0 && (is_punct(b',') || is_punct(b')'));
                let closes_bracket_group = self.bracket_depth != 0 && is_punct(b']');

                if opens_group || inside_paren_group || closes_bracket_group {
                    self.cursor.bump_to_token(token);
                    break atom;
                } else {
                    token
                }
            } else {
                self.cursor.next()
            };

            let is_compile_time = if token.kind.is_punct_char(b'.') {
                false
            } else if token.kind.is_operator(OperatorKind::PathSep) {
                true
            } else {
                // No further field access found.
                self.cursor.bump_to_token(token);
                break atom;
            };

            if self.cursor.lexer().peek_byte(0) == Some(&b'?') {
                atom = early_return(self, atom, None);
                continue;
            }

            let next_token = self.cursor.next();
            let (next_atom, next_err_token) =
                if let TokenKind::Number(underscores) = next_token.kind {
                    (
                        Expr::Literal(ExprLiteral::Integer {
                            underscores,
                            span: next_token.span,
                        }),
                        None,
                    )
                } else {
                    self.cursor.bump_to_token(next_token);
                    let value = Name::parse(self.cursor);
                    let err = if let Name::Err(token) = value {
                        Some(token)
                    } else {
                        None
                    };
                    (Expr::Named { value }, err)
                };

            err_token = next_err_token;

            if self.cursor.lexer().peek_byte(0) == Some(&b'?') {
                atom = early_return(self, atom, Some(self.cursor.alloc(next_atom)));
                continue;
            }

            atom = Expr::FieldAccess {
                span: token.span,
                base: self.cursor.alloc(atom),
                member: self.cursor.alloc(next_atom),
                is_compile_time,
            };
        }
    }

    #[inline(always)]
    fn push_atom(&mut self, atom: Expr<'a>) {
        self.stacks.push(FrameKind::Value(atom));
    }

    #[inline(always)]
    fn push_unary(&mut self, op: UnaryOp, span: SpanRange) {
        self.stacks.push(FrameKind::UnaryToken { kind: op, span });
    }

    #[inline(always)]
    fn push_binary(&mut self, op: BinaryOp, span: SpanRange) {
        self.stacks.push(FrameKind::BinaryToken { kind: op, span });
    }

    #[inline(always)]
    fn push_paren(&mut self, open: u32) {
        self.paren_depth += 1;
        self.stacks.push(FrameKind::ParenToken { open });
    }

    #[inline(always)]
    fn push_bracket(&mut self, before: Option<&'a Expr<'a>>, open: u32) {
        self.bracket_depth += 1;
        self.stacks.push(FrameKind::BracketToken { before, open });
    }

    #[inline(always)]
    fn push_if_unary(&mut self, token: Token) -> bool {
        if let Some(op) = UnaryOp::matches(token.kind) {
            self.push_unary(op, token.span);
            true
        } else {
            false
        }
    }

    #[inline(always)]
    fn push_if_paren(&mut self, token: Token) -> bool {
        if token.kind.is_punct_char(b'(') {
            self.push_paren(token.span.start());
            true
        } else {
            false
        }
    }

    #[inline(always)]
    fn push_if_bracket(&mut self, before: Option<&'a Expr<'a>>, token: Token) -> bool {
        if token.kind.is_punct_char(b'[') {
            self.push_bracket(before, token.span.start());
            true
        } else {
            false
        }
    }

    #[inline(always)]
    fn consume_loop(&mut self, mut consume: impl FnMut(&mut Self, Token) -> bool) {
        loop {
            let token = self.cursor.next();

            if consume(self, token) {
                continue;
            }

            self.cursor.bump_to_token(token);
            break;
        }
    }
}

#[cold]
fn err_incomplete_unary(cursor: &mut Cursor<'_>, span: SpanRange) {
    let error = SyntaxError::Msg {
        msg: "incomplete unary expression: operator is missing its operand".into(),
        span,
    };

    cursor.error(error);
}

#[cold]
fn err_incomplete_binary(cursor: &mut Cursor<'_>, op: BinaryOp, span: SpanRange) {
    let msg = if op == BinaryOp::Cast {
        "incomplete value cast expression: type is missing after the cast operator"
    } else if op == BinaryOp::Range {
        "incomplete value range expression: range endpoint is missing"
    } else {
        "incomplete binary expression: operator is missing a right-hand operand"
    }
    .into();

    cursor.error(SyntaxError::Msg { msg, span });
}

#[cold]
fn err_incomplete_bracket(cursor: &mut Cursor<'_>, span: SpanRange) {
    let error: SyntaxError = SyntaxError::Msg {
        msg: "incomplete slice expression: missing closing `]`".into(),
        span,
    };

    cursor.error(error);
}

#[cold]
fn err_incomplete_paren(cursor: &mut Cursor<'_>, span: SpanRange) {
    let error = SyntaxError::Msg {
        msg: "incomplete parenthesized expression: missing closing `)`".into(),
        span,
    };
    cursor.error(error);
}

#[cold]
fn err_incomplete_callee(cursor: &mut Cursor<'_>, span: SpanRange) {
    let error = SyntaxError::Msg {
        msg: "incomplete callee: missing closing `)`".into(),
        span,
    };
    cursor.error(error);
}
