use {
    crate::{
        lexer::Lexer,
        parser::parse::{BinaryOp, Expr, ExprLiteral, UnaryOp},
        tools::cursor::Cursor,
    },
    bumpalo::Bump,
};

fn parse<'a>(source: &'a str, bump: &'a Bump) -> Expr<'a> {
    let lexer = Lexer::new(source.as_bytes()).unwrap();
    let mut cursor = Cursor::<false>::new(lexer, bump);
    Expr::parse(&mut cursor)
}

#[cfg(test)]
mod unary_and_basic_binary_tests {
    use {super::*, bumpalo::Bump};

    #[test]
    fn parse_unary_single_with_named_operand() {
        let bumpalo = Bump::new();

        for (input, expected_op) in [
            ("!Foo", UnaryOp::Not),
            ("-Foo", UnaryOp::Neg),
            ("*Foo", UnaryOp::Deref),
        ] {
            let parsed = parse(input, &bumpalo);
            assert!(
                matches!(
                    parsed,
                    Expr::Unary {
                        op,
                        expr: Expr::Named { .. },
                        ..
                    } if op == expected_op
                ),
                "Expected unary operator for input `{input}` is `{:?}`, but received: `{:?}`",
                expected_op,
                parsed
            );
        }
    }

    #[test]
    fn parse_unary_two_level_chains_with_operand() {
        let bumpalo = Bump::new();

        // `!-Foo` -> `!( -Foo )`
        let cases = [
            ("!!Foo", UnaryOp::Not, UnaryOp::Not),
            ("!-Foo", UnaryOp::Not, UnaryOp::Neg),
            ("!*Foo", UnaryOp::Not, UnaryOp::Deref),
            ("-!Foo", UnaryOp::Neg, UnaryOp::Not),
            ("-*Foo", UnaryOp::Neg, UnaryOp::Deref),
            ("*!Foo", UnaryOp::Deref, UnaryOp::Not),
            ("*-Foo", UnaryOp::Deref, UnaryOp::Neg),
        ];

        for (input, expected_outer, expected_inner) in cases {
            let parsed = parse(input, &bumpalo);
            assert!(
                matches!(
                    parsed,
                    Expr::Unary {
                        op: outer,
                        expr: Expr::Unary {
                            op: inner,
                            expr: Expr::Named { .. },
                            ..
                        },
                        ..
                    } if outer == expected_outer && *inner == expected_inner
                ),
                "Expected chain for input `{input}` ({:?} -> {:?}), received: {:?}",
                expected_outer,
                expected_inner,
                parsed
            );
        }
    }

    #[test]
    fn parse_unary_deep_chain() {
        let bumpalo = Bump::new();

        // `!!-*!Foo` -> `Not(Not(Neg(Deref(Not(Named(Foo))))))`
        let parsed = parse("!!-*!Foo", &bumpalo);
        assert!(
            matches!(
                parsed,
                Expr::Unary {
                    op: UnaryOp::Not,
                    expr: Expr::Unary {
                        op: UnaryOp::Not,
                        expr: Expr::Unary {
                            op: UnaryOp::Neg,
                            expr: Expr::Unary {
                                op: UnaryOp::Deref,
                                expr: Expr::Unary {
                                    op: UnaryOp::Not,
                                    expr: Expr::Named { .. },
                                    ..
                                },
                                ..
                            },
                            ..
                        },
                        ..
                    },
                    ..
                }
            ),
            "Deep single chain parsed differently than expected: {:?}",
            parsed
        );
    }

    #[test]
    fn parse_binary_basic_literals() {
        let bumpalo = Bump::new();

        let cases = [
            ("1 + 2", BinaryOp::Add),
            ("1 - 2", BinaryOp::Sub),
            ("1 * 2", BinaryOp::Mul),
            ("1 / 2", BinaryOp::Div),
            ("1 % 2", BinaryOp::Rem),
            ("1 << 2", BinaryOp::Shl),
            ("1 >> 2", BinaryOp::Shr),
            ("1 < 2", BinaryOp::Lt),
            ("1 <= 2", BinaryOp::Le),
            ("1 > 2", BinaryOp::Gt),
            ("1 >= 2", BinaryOp::Ge),
            ("1 == 2", BinaryOp::Eq),
            ("1 != 2", BinaryOp::Ne),
            ("1 & 2", BinaryOp::BitAnd),
            ("1 ^ 2", BinaryOp::BitXor),
            ("1 | 2", BinaryOp::BitOr),
            ("1 && 2", BinaryOp::And),
            ("1 || 2", BinaryOp::Or),
        ];

        for (input, expected_op) in cases {
            let parsed = parse(input, &bumpalo);
            assert!(
                matches!(
                    parsed,
                    Expr::Binary {
                        op,
                        left: Expr::Literal(super::ExprLiteral::Integer { .. }),
                        right: Expr::Literal(super::ExprLiteral::Integer { .. }),
                        ..
                    } if op == expected_op
                ),
                "Expected binary operator for input `{input}` is `{:?}`, but received: `{:?}`",
                expected_op,
                parsed
            );
        }
    }

    #[test]
    fn parse_unary_with_binary_precedence() {
        let bumpalo = Bump::new();

        // `-Foo * 2` -> `(-Foo) * 2` (root side `Mul`, left side `Unary(Neg)`)
        let mul_with_neg = parse("-Foo * 2", &bumpalo);
        assert!(
            matches!(
                mul_with_neg,
                Expr::Binary {
                    op: BinaryOp::Mul,
                    left: Expr::Unary {
                        op: UnaryOp::Neg,
                        expr: Expr::Named { .. },
                        ..
                    },
                    right: Expr::Literal(super::ExprLiteral::Integer { .. }),
                    ..
                }
            ),
            "Expected `(-Foo) * 2`, got: {:?}",
            mul_with_neg
        );

        // `*Foo + 1` -> `(*Foo) + 1` (root side `Add`, left side `Unary(Deref)`)
        let add_with_deref = parse("*Foo + 1", &bumpalo);
        assert!(
            matches!(
                add_with_deref,
                Expr::Binary {
                    op: BinaryOp::Add,
                    left: Expr::Unary {
                        op: UnaryOp::Deref,
                        expr: Expr::Named { .. },
                        ..
                    },
                    right: Expr::Literal(super::ExprLiteral::Integer { .. }),
                    ..
                }
            ),
            "Expected `(*Foo) + 1`, got: {:?}",
            add_with_deref
        );
    }
}

#[cfg(test)]
mod precedence_tests {
    use {super::*, bumpalo::Bump};

    macro_rules! assert_op {
        ($expr:expr, $expected_op:path, bin, $right_kind:tt) => {{
            let parsed = $expr;

            assert!(
                matches!(
                    parsed,
                    Expr::Binary {
                        op,
                        left: Expr::Binary { .. },
                        right: $right_kind,
                        ..
                    } if op == $expected_op
                ),
                "\
                Expected root operator: {:?}
                Expected left operand: Binary Actual expression: {:#?}",
                $expected_op,
                parsed
            );
        }};

        ($expr:expr, $expected_op:path, $left_kind:tt, bin) => {{
            let parsed = $expr;

            assert!(
                matches!(
                    parsed,
                    Expr::Binary {
                        op,
                        left: $left_kind,
                        right: Expr::Binary { .. },
                        ..
                    } if op == $expected_op
                ),
                "\
                Expected root operator: {:?}
                Expected right operand: Binary Actual expression: {:#?}",
                $expected_op,
                parsed
            );
        }};
    }

    #[test]
    fn multiplicative_precedence_and_associativity() {
        let bumpalo = Bump::new();

        // `*`, `/`, and `%` have equal precedence and are left-associative.
        assert_op!(parse("1 * 2 / 3", &bumpalo), BinaryOp::Div, bin, _);
        assert_op!(parse("1 / 2 * 3", &bumpalo), BinaryOp::Mul, bin, _);
        assert_op!(parse("1 * 2 % 3", &bumpalo), BinaryOp::Rem, bin, _);
        assert_op!(parse("1 % 2 / 3", &bumpalo), BinaryOp::Div, bin, _);
    }

    #[test]
    fn additive_over_multiplicative() {
        let bumpalo = Bump::new();

        // `+` and `-` have lower precedence than multiplicative operators,
        // so the right operand should be a Binary expression.
        assert_op!(parse("1 + 2 * 3", &bumpalo), BinaryOp::Add, _, bin);
        assert_op!(parse("1 + 2 / 3", &bumpalo), BinaryOp::Add, _, bin);
        assert_op!(parse("1 + 2 % 3", &bumpalo), BinaryOp::Add, _, bin);

        assert_op!(parse("1 - 2 * 3", &bumpalo), BinaryOp::Sub, _, bin);
        assert_op!(parse("1 - 2 / 3", &bumpalo), BinaryOp::Sub, _, bin);
        assert_op!(parse("1 - 2 % 3", &bumpalo), BinaryOp::Sub, _, bin);

        // Operators at the same precedence level are left-associative.
        assert_op!(parse("1 + 2 - 3", &bumpalo), BinaryOp::Sub, bin, _);
        assert_op!(parse("1 - 2 + 3", &bumpalo), BinaryOp::Add, bin, _);
    }

    #[test]
    fn shift_precedence() {
        let bumpalo = Bump::new();

        // Addition and subtraction have higher precedence than shift operators.
        assert_op!(parse("1 << 2 + 3", &bumpalo), BinaryOp::Shl, _, bin);
        assert_op!(parse("1 >> 2 - 3", &bumpalo), BinaryOp::Shr, _, bin);

        // Shift operators are left-associative.
        assert_op!(parse("1 << 2 >> 3", &bumpalo), BinaryOp::Shr, bin, _);
        assert_op!(parse("1 >> 2 << 3", &bumpalo), BinaryOp::Shl, bin, _);
    }

    #[test]
    fn relational_over_shift() {
        let bumpalo = Bump::new();

        // Shift operators (`<<`, `>>`) have higher precedence than
        // relational operators (`<`, `<=`, `>`, `>=`).
        assert_op!(parse("1 << 2 < 3", &bumpalo), BinaryOp::Lt, bin, _);
        assert_op!(parse("1 >> 2 <= 3", &bumpalo), BinaryOp::Le, bin, _);
        assert_op!(parse("1 << 2 > 3", &bumpalo), BinaryOp::Gt, bin, _);
        assert_op!(parse("1 >> 2 >= 3", &bumpalo), BinaryOp::Ge, bin, _);
    }

    #[test]
    fn equality_over_relational() {
        let bumpalo = Bump::new();

        // Relational operators have higher precedence than equality operators (`==`, `!=`).
        assert_op!(parse("1 < 2 == 3", &bumpalo), BinaryOp::Eq, bin, _);
        assert_op!(parse("1 <= 2 != 3", &bumpalo), BinaryOp::Ne, bin, _);
        assert_op!(parse("1 > 2 == 3", &bumpalo), BinaryOp::Eq, bin, _);
        assert_op!(parse("1 >= 2 != 3", &bumpalo), BinaryOp::Ne, bin, _);

        // Equality operators are left-associative.
        assert_op!(parse("1 == 2 != 3", &bumpalo), BinaryOp::Ne, bin, _);
        assert_op!(parse("1 != 2 == 3", &bumpalo), BinaryOp::Eq, bin, _);
    }

    #[test]
    fn bitwise_hierarchy_and_logical_hierarchy() {
        let bumpalo = Bump::new();

        // Precedence hierarchy: Eq -> BitAnd -> BitXor -> BitOr.
        assert_op!(parse("1 == 2 & 3", &bumpalo), BinaryOp::BitAnd, bin, _);
        assert_op!(parse("1 & 2 ^ 3", &bumpalo), BinaryOp::BitXor, bin, _);
        assert_op!(parse("1 ^ 2 | 3", &bumpalo), BinaryOp::BitOr, bin, _);

        // Logical operators have lower precedence than bitwise OR:
        // BitOr -> Logical AND (`&&`) -> Logical OR (`||`).
        assert_op!(parse("1 | 2 && 3", &bumpalo), BinaryOp::And, bin, _);
        assert_op!(parse("1 && 2 || 3", &bumpalo), BinaryOp::Or, bin, _);

        // Logical operators at the same precedence level are left-associative.
        assert_op!(parse("1 && 2 && 3", &bumpalo), BinaryOp::And, bin, _);
        assert_op!(parse("1 || 2 || 3", &bumpalo), BinaryOp::Or, bin, _);
    }

    #[test]
    fn full_chain_smoke_test() {
        let bumpalo = Bump::new();

        // An end-to-end test combining all precedence levels:
        // The root operator should be `||`.
        // The left operand contains `&&`, while the right operand may contain
        // other binary expressions. Since `&&` has higher precedence, it binds first.
        assert_op!(
            parse("1 + 2 * 3 == 7 && 4 << 1 >= 8 || 5 & 3 != 1", &bumpalo),
            BinaryOp::Or,
            bin,
            _
        );
    }

    #[test]
    fn cast_precedence_and_associativity() {
        let bumpalo = Bump::new();

        // Multiplicative operators have higher precedence than `as` casts:
        // `1 * 2 as i64` -> `(1 * 2) as i64`
        // (root: `Cast`, left operand: `Binary` -> `*`)
        assert_op!(parse("1 * 2 as i64", &bumpalo), BinaryOp::Cast, bin, _);
        assert_op!(parse("1 / 2 as f64", &bumpalo), BinaryOp::Cast, bin, _);
        assert_op!(parse("1 % 2 as u32", &bumpalo), BinaryOp::Cast, bin, _);

        // `as` casts have higher precedence than addition and subtraction:
        // `1 + 2 as i64` -> `1 + (2 as i64)`
        // (root: `Add`, right operand: `Binary` -> `Cast`)
        assert_op!(parse("1 + 2 as i64", &bumpalo), BinaryOp::Add, _, bin);
        assert_op!(parse("1 - 2 as i64", &bumpalo), BinaryOp::Sub, _, bin);

        // Chained `as` casts should be left-associative:
        // `1 as i32 as i64` -> `(1 as i32) as i64`
        // (root: `Cast`, left operand: `Binary` -> `Cast`)
        assert_op!(parse("1 as i32 as i64", &bumpalo), BinaryOp::Cast, bin, _);
    }

    #[test]
    fn cast_with_comparisons_and_logical_ops() {
        let bumpalo = Bump::new();

        // Casts should have higher precedence than comparison and logical operators:
        // `1 + 2 as i32 == 3` -> `(1 + (2 as i32)) == 3`
        // (root: `Eq`, left operand: `Binary`)
        assert_op!(parse("1 + 2 as i32 == 3", &bumpalo), BinaryOp::Eq, bin, _);

        // `1 as i32 < 2 && 3 as i32 < 4` -> root: `And`
        // Both operands should be Binary expressions.
        assert_op!(
            parse("1 as i32 < 2 && 3 as i32 < 4", &bumpalo),
            BinaryOp::And,
            bin,
            _
        );
    }

    #[test]
    fn range_precedence_with_arithmetic_and_cast() {
        let bumpalo = Bump::new();

        // Arithmetic operators have higher precedence than the `..` range operator:
        // `1 + 2..3 + 4` -> `(1 + 2)..(3 + 4)`
        // (root: `Range`, both operands: `Binary`)
        assert_op!(parse("1 + 2..3 + 4", &bumpalo), BinaryOp::Range, bin, _);
        assert_op!(parse("1 * 2..3 * 4", &bumpalo), BinaryOp::Range, bin, _);

        // `as` casts also have higher precedence than the `..` range operator:
        // `1 as usize..2 as usize` -> `(1 as usize)..(2 as usize)`
        assert_op!(
            parse("1 as usize..2 as usize", &bumpalo),
            BinaryOp::Range,
            bin,
            _
        );

        // A range with a cast on the left-hand side only:
        // `1 as i32..2` -> `(1 as i32)..2`
        // (root: `Range`, left operand: `Binary`, right operand: literal)
        assert_op!(parse("1 as i32..2", &bumpalo), BinaryOp::Range, bin, _);

        // A range with a cast on the right-hand side only:
        // `1..2 as i32` -> `1..(2 as i32)`
        // (root: `Range`, left operand: literal, right operand: `Binary`)
        assert_op!(parse("1..2 as i32", &bumpalo), BinaryOp::Range, _, bin);
    }

    #[test]
    fn range_with_comparison_and_logical_ops() {
        let bumpalo = Bump::new();

        // The `..` range operator should have higher precedence than
        // equality and relational operators:
        // `1..2 == 3..4` -> `(1..2) == (3..4)`
        // (root: `Eq`, both operands: `Binary`)
        assert_op!(parse("1..2 == 3..4", &bumpalo), BinaryOp::Eq, bin, _);

        // Combining casts, ranges, and comparisons:
        // `1 as i32..2 as i32 == 3..4` -> `((1 as i32)..(2 as i32)) == (3..4)`
        assert_op!(
            parse("1 as i32..2 as i32 == 3..4", &bumpalo),
            BinaryOp::Eq,
            bin,
            _
        );

        // Combining ranges with logical operators:
        // `1..2 == 1..2 && 3..4 != 5..6` -> root: `And`
        assert_op!(
            parse("1..2 == 1..2 && 3..4 != 5..6", &bumpalo),
            BinaryOp::And,
            bin,
            _
        );
    }

    #[test]
    fn grouping_overrides_precedence() {
        let bumpalo = Bump::new();

        // Parentheses force addition to be evaluated before multiplication:
        // `(1 + 2) * 3` -> root: `Mul`, left operand: `Group`
        assert!(matches!(
            parse("(1 + 2) * 3", &bumpalo),
            Expr::Binary {
                op: BinaryOp::Mul,
                left: Expr::Group { .. },
                ..
            }
        ));

        // The same behavior applies to the right-hand operand:
        // `1 * (2 + 3)` -> root: `Mul`, right operand: `Group`
        assert!(matches!(
            parse("1 * (2 + 3)", &bumpalo),
            Expr::Binary {
                op: BinaryOp::Mul,
                right: Expr::Group { .. },
                ..
            }
        ));

        // Parentheses can also override precedence between comparison
        // and logical operators:
        // `(1 || 2) && 3` -> root: `And`, left operand: `Group`
        assert!(matches!(
            parse("(1 || 2) && 3", &bumpalo),
            Expr::Binary {
                op: BinaryOp::And,
                left: Expr::Group { .. },
                ..
            }
        ));
    }

    #[test]
    fn grouping_with_cast_and_range() {
        let bumpalo = Bump::new();

        // Force addition to be evaluated before the `as` cast:
        // `(1 + 2) as i64` -> root: `Cast`, left operand: `Group`
        assert!(matches!(
            parse("(1 + 2) as i64", &bumpalo),
            Expr::Binary {
                op: BinaryOp::Cast,
                left: Expr::Group { .. },
                ..
            }
        ));

        // Force a range expression to be grouped before comparison:
        // `(1..2) == 3..4` -> root: `Eq`, left operand: `Group`
        assert!(matches!(
            parse("(1..2) == 3..4", &bumpalo),
            Expr::Binary {
                op: BinaryOp::Eq,
                left: Expr::Group { .. },
                ..
            }
        ));

        // Use grouping to explicitly define range boundaries:
        // `(1 + 2)..(3 * 4)` -> root: `Range`,
        // both operands: `Group`
        assert!(matches!(
            parse("(1 + 2)..(3 * 4)", &bumpalo),
            Expr::Binary {
                op: BinaryOp::Range,
                left: Expr::Group { .. },
                right: Expr::Group { .. },
                ..
            }
        ));
    }
}

#[cfg(test)]
mod postfix_and_composite_expr_tests {
    use {super::*, bumpalo::Bump};

    #[test]
    fn parse_field_access_dot_and_compile_time_path() {
        let bumpalo = Bump::new();

        // `.` access: `is_compile_time: false` and left-associative
        // (`a.b.c` -> `(a.b).c`)
        let dot_chain = parse("a.b.c", &bumpalo);
        assert!(
            matches!(
                dot_chain,
                Expr::FieldAccess {
                    base: Expr::FieldAccess {
                        base: Expr::Named { .. },
                        member: Expr::Named { .. },
                        is_compile_time: false,
                        ..
                    },
                    member: Expr::Named { .. },
                    is_compile_time: false,
                    ..
                }
            ),
            "Expected a left-associative `.` chain, got: {:#?}",
            dot_chain
        );

        // `::` access: `is_compile_time: true`
        let static_access = parse("Type::member", &bumpalo);
        assert!(
            matches!(
                static_access,
                Expr::FieldAccess {
                    base: Expr::Named { .. },
                    member: Expr::Named { .. },
                    is_compile_time: true,
                    ..
                }
            ),
            "Expected `::` access (`is_compile_time: true`), got: {:#?}",
            static_access
        );
    }

    #[test]
    fn parse_call_and_index_access() {
        let bumpalo = Bump::new();

        // Multiple arguments: `foo(1, bar)` -> `args.len() == 2`
        let call = parse("foo(1, bar)", &bumpalo);
        assert!(
            matches!(
                call,
                Expr::Call {
                    callee: Expr::Named { .. },
                    args: [
                        Expr::Literal(super::ExprLiteral::Integer { .. }),
                        Expr::Named { .. }
                    ],
                    ..
                }
            ),
            "Expected a `Call` with 2 arguments, got: {:#?}",
            call
        );

        // Index access: `arr[0]` -> `target: Some(...)`, `index: Some(...)`
        let index = parse("arr[0]", &bumpalo);
        assert!(
            matches!(
                index,
                Expr::IndexAccess {
                    target: Some(Expr::Named { .. }),
                    index: Some(Expr::Literal(super::ExprLiteral::Integer { .. })),
                    ..
                }
            ),
            "Expected `IndexAccess`, got: {:#?}",
            index
        );
    }

    #[test]
    fn parse_early_return_after_call_with_and_without_variant() {
        let bumpalo = Bump::new();

        // `foo().?` -> `EarlyReturn { base: Call(foo), target_variant: None }`
        let plain_early_return = parse("foo().?", &bumpalo);
        assert!(
            matches!(
                plain_early_return,
                Expr::EarlyReturn {
                    base: Expr::Call {
                        callee: Expr::Named { .. },
                        args: [],
                        ..
                    },
                    target_variant: None,
                    ..
                }
            ),
            "Expected `foo().?` (`target_variant: None`), got: {:#?}",
            plain_early_return
        );

        // `foo()?.Err` -> `EarlyReturn { base: Call(foo), target_variant: Some(Err) }`
        let variant_early_return = parse("foo().Err?", &bumpalo);
        assert!(
            matches!(
                variant_early_return,
                Expr::EarlyReturn {
                    base: Expr::Call {
                        callee: Expr::Named { .. },
                        args: [],
                        ..
                    },
                    target_variant: Some(Expr::Named { .. }),
                    ..
                }
            ),
            "Expected `foo()?.Err` (`target_variant: Some(...))`, got: {:#?}",
            variant_early_return
        );
    }

    #[test]
    fn parse_postfix_chains_and_precedence_over_binary() {
        let bumpalo = Bump::new();

        // EarlyReturn -> IndexAccess -> Call -> FieldAccess -> Named
        let chain = parse("obj.method(x)[0].Err?", &bumpalo);
        assert!(
            matches!(
                chain,
                Expr::EarlyReturn {
                    base: Expr::IndexAccess {
                        target: Some(Expr::Call {
                            callee: Expr::FieldAccess {
                                base: Expr::Named { .. },
                                member: Expr::Named { .. },
                                is_compile_time: false,
                                ..
                            },
                            args: [Expr::Named { .. }],
                            ..
                        }),
                        index: Some(Expr::Literal(super::ExprLiteral::Integer { .. })),
                        ..
                    },
                    target_variant: Some(Expr::Named { .. }),
                    ..
                }
            ),
            "Expected a postfix chain, got: {:#?}",
            chain
        );

        // Postfix expressions have higher precedence than binary operators:
        // `foo().? + 1` -> `(foo().?) + 1`
        // (root: `Add`, left operand: `EarlyReturn`)
        let with_add = parse("foo().? + 1", &bumpalo);
        assert!(
            matches!(
                with_add,
                Expr::Binary {
                    op: BinaryOp::Add,
                    left: Expr::EarlyReturn { .. },
                    right: Expr::Literal(super::ExprLiteral::Integer { .. }),
                    ..
                }
            ),
            "Expected `(foo().?) + 1`, got: {:?}",
            with_add
        );
    }

    #[test]
    fn parse_group_vs_tuple() {
        let bumpalo = Bump::new();

        // A single parenthesized expression: `(1 + 2)` -> `Group`
        let grouped = parse("(1 + 2)", &bumpalo);
        assert!(
            matches!(
                grouped,
                Expr::Group {
                    item: Expr::Binary {
                        op: BinaryOp::Add,
                        ..
                    },
                    ..
                }
            ),
            "Expected `Group`, got: {:?}",
            grouped
        );

        // A tuple with multiple elements: `(1, 2, 3)` -> `Tuple` (3 elements)
        let tuple = parse("(1, 2, 3)", &bumpalo);
        assert!(
            matches!(
                tuple,
                Expr::Tuple {
                    items: [
                        Expr::Literal(super::ExprLiteral::Integer { .. }),
                        Expr::Literal(super::ExprLiteral::Integer { .. }),
                        Expr::Literal(super::ExprLiteral::Integer { .. }),
                    ],
                    ..
                }
            ),
            "Expected a `Tuple` with 3 elements, got: {:#?}",
            tuple
        );

        // A single-element tuple with a trailing comma: `(1,)` -> `Tuple` (1 element)
        let single_tuple = parse("(1,)", &bumpalo);
        assert!(
            matches!(
                single_tuple,
                Expr::Tuple {
                    items: [Expr::Literal(super::ExprLiteral::Integer { .. })],
                    ..
                }
            ),
            "Expected a `Tuple` with 1 element, got: {:#?}",
            single_tuple
        );
    }

    #[test]
    fn parse_call_with_tuple_and_group_callee() {
        let bumpalo = Bump::new();

        let tuple_call = parse("(1, )()", &bumpalo);
        assert!(
            matches!(
                tuple_call,
                Expr::Call {
                    callee: Expr::Tuple { .. },
                    ..
                }
            ),
            "Expected `Call` with `Tuple` callee, got: {:?}",
            tuple_call
        );

        let group_call = parse("(foo)()", &bumpalo);
        assert!(
            matches!(
                group_call,
                Expr::Call {
                    callee: Expr::Group { .. },
                    ..
                }
            ),
            "Expected `Call` with `Group` callee, got: {:?}",
            group_call
        );
    }
}
