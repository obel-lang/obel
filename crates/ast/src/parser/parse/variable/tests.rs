use {
    crate::{
        lexer::Lexer,
        parser::parse::{DestructuredField, DestructuredVariable, Variable, VariableName},
        tools::cursor::Cursor,
    },
    bumpalo::Bump,
};

fn parse<'a>(src: &'a str, bump: &'a Bump) -> Variable<'a> {
    let lexer = Lexer::new(src.as_bytes()).unwrap();
    let mut cursor = Cursor::<false>::new(lexer, bump);
    Variable::parse(&mut cursor)
}

#[test]
fn named_single() {
    let bump = Bump::new();
    let value = parse("foo", &bump);

    assert!(matches!(value, Variable::Named(VariableName::Single(_))));
}

#[test]
fn named_path() {
    let bump = Bump::new();
    let value = parse("foo::bar::baz", &bump);

    assert!(matches!(value, Variable::Named(VariableName::Path(_))));

    let Variable::Named(VariableName::Path(path)) = value else {
        unreachable!()
    };

    assert_eq!(path.len(), 3);
}

#[test]
fn tuple_empty() {
    let bump = Bump::new();
    let value = parse("()", &bump);

    let Variable::Destructured(DestructuredVariable::Tuple { items, .. }) = value else {
        panic!("expected tuple");
    };

    assert!(items.is_empty());
}

#[test]
fn tuple_single() {
    let bump = Bump::new();
    let value = parse("(foo)", &bump);

    let Variable::Destructured(DestructuredVariable::Tuple { items, .. }) = value else {
        panic!("expected tuple");
    };

    assert_eq!(items.len(), 1);
    assert!(matches!(
        items[0],
        DestructuredField::Value(Variable::Named(_))
    ));
}

#[test]
fn tuple_multiple() {
    let bump = Bump::new();
    let value = parse("(foo, bar, baz)", &bump);

    let Variable::Destructured(DestructuredVariable::Tuple { items, .. }) = value else {
        panic!("expected tuple");
    };

    assert_eq!(items.len(), 3);
}

#[test]
fn tuple_trailing_comma() {
    let bump = Bump::new();
    let value = parse("(foo, bar,)", &bump);

    let Variable::Destructured(DestructuredVariable::Tuple { items, .. }) = value else {
        panic!("expected tuple");
    };

    assert_eq!(items.len(), 2);
}

#[test]
fn enum_empty() {
    let bump = Bump::new();
    let value = parse("Some()", &bump);

    let Variable::Destructured(DestructuredVariable::Enum { fields, .. }) = value else {
        panic!("expected enum");
    };

    assert!(fields.is_empty());
}

#[test]
fn enum_single() {
    let bump = Bump::new();
    let value = parse("Some(foo)", &bump);

    let Variable::Destructured(DestructuredVariable::Enum { fields, .. }) = value else {
        panic!("expected enum");
    };

    assert_eq!(fields.len(), 1);
}

#[test]
fn enum_multiple() {
    let bump = Bump::new();
    let value = parse("Some(foo, bar, baz)", &bump);

    let Variable::Destructured(DestructuredVariable::Enum { fields, .. }) = value else {
        panic!("expected enum");
    };

    assert_eq!(fields.len(), 3);
}

#[test]
fn enum_with_path() {
    let bump = Bump::new();
    let value = parse("Option::Some(foo)", &bump);

    let Variable::Destructured(DestructuredVariable::Enum { target, fields, .. }) = value else {
        panic!("expected enum");
    };

    assert!(matches!(target, VariableName::Path(_)));
    assert_eq!(fields.len(), 1);
}

#[test]
fn struct_empty() {
    let bump = Bump::new();
    let value = parse("User {}", &bump);

    let Variable::Destructured(DestructuredVariable::Struct { fields, .. }) = value else {
        panic!("expected struct");
    };

    assert!(fields.is_empty());
}

#[test]
fn struct_single() {
    let bump = Bump::new();
    let value = parse("User { name }", &bump);

    let Variable::Destructured(DestructuredVariable::Struct { fields, .. }) = value else {
        panic!("expected struct");
    };

    assert_eq!(fields.len(), 1);
    assert!(matches!(fields[0], DestructuredField::Value(_)));
}

#[test]
fn struct_multiple() {
    let bump = Bump::new();
    let value = parse("User { name, age, email }", &bump);

    let Variable::Destructured(DestructuredVariable::Struct { fields, .. }) = value else {
        panic!("expected struct");
    };

    assert_eq!(fields.len(), 3);
}

#[test]
fn struct_trailing_comma() {
    let bump = Bump::new();
    let value = parse("User { name, age, }", &bump);

    let Variable::Destructured(DestructuredVariable::Struct { fields, .. }) = value else {
        panic!("expected struct");
    };

    assert_eq!(fields.len(), 2);
}

#[test]
fn struct_renamed_field() {
    let bump = Bump::new();
    let value = parse("User { name: username }", &bump);

    let Variable::Destructured(DestructuredVariable::Struct { fields, .. }) = value else {
        panic!("expected struct");
    };

    assert_eq!(fields.len(), 1);
    assert!(matches!(fields[0], DestructuredField::Renamed { .. }));
}

#[test]
fn struct_mixed_fields() {
    let bump = Bump::new();
    let value = parse("User { name, age: years, email }", &bump);

    let Variable::Destructured(DestructuredVariable::Struct { fields, .. }) = value else {
        panic!("expected struct");
    };

    assert_eq!(fields.len(), 3);

    assert!(matches!(fields[0], DestructuredField::Value(_)));
    assert!(matches!(fields[1], DestructuredField::Renamed { .. }));
    assert!(matches!(fields[2], DestructuredField::Value(_)));
}

#[test]
fn nested_tuple() {
    let bump = Bump::new();
    let value = parse("(foo, (bar, baz))", &bump);

    let Variable::Destructured(DestructuredVariable::Tuple { items, .. }) = value else {
        panic!("expected tuple");
    };

    assert_eq!(items.len(), 2);

    assert!(matches!(
        items[1],
        DestructuredField::Value(Variable::Destructured(DestructuredVariable::Tuple { .. }))
    ));
}

#[test]
fn nested_enum() {
    let bump = Bump::new();
    let value = parse("Some((foo, bar))", &bump);

    let Variable::Destructured(DestructuredVariable::Enum { fields, .. }) = value else {
        panic!("expected enum");
    };

    assert_eq!(fields.len(), 1);

    assert!(matches!(
        fields[0],
        DestructuredField::Value(Variable::Destructured(DestructuredVariable::Tuple { .. }))
    ));
}

#[test]
fn nested_struct() {
    let bump = Bump::new();
    let value = parse("User { address: Address { city } }", &bump);

    let Variable::Destructured(DestructuredVariable::Struct { fields, .. }) = value else {
        panic!("expected struct");
    };

    assert_eq!(fields.len(), 1);

    assert!(matches!(
        fields[0],
        DestructuredField::Renamed {
            value: Variable::Destructured(DestructuredVariable::Struct { .. }),
            ..
        }
    ));
}

#[test]
fn deeply_nested_mixed() {
    let bump = Bump::new();

    let value = parse(
        "User { data: Some((foo, Address { city, country })) }",
        &bump,
    );

    assert!(matches!(
        value,
        Variable::Destructured(DestructuredVariable::Struct { .. })
    ));
}

#[test]
fn deeply_nested_tuple() {
    let bump = Bump::new();

    let depth = 100;
    let src = format!("{}foo{}", "(".repeat(depth), ")".repeat(depth));

    let value = parse(&src, &bump);

    assert!(matches!(
        value,
        Variable::Destructured(DestructuredVariable::Tuple { .. })
    ));
}

#[test]
fn deeply_nested_struct() {
    let bump = Bump::new();

    let depth = 100;
    let mut src = String::new();

    for i in 0..depth {
        src.push_str(&format!("S{i} {{ "));
    }

    src.push_str("foo");

    for _ in 0..depth {
        src.push_str(" }");
    }

    let value = parse(&src, &bump);

    assert!(matches!(
        value,
        Variable::Destructured(DestructuredVariable::Struct { .. })
    ));
}
