use {
    ast::{lexer::Lexer, parser::parse::Variable, tools::cursor::Cursor},
    bumpalo::Bump,
    criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main},
    std::hint::black_box,
};

fn parse<'a>(src: &'a str, bump: &'a Bump) -> Variable<'a> {
    let lexer = Lexer::new(src.as_bytes()).unwrap();
    let mut cursor = Cursor::<false>::new(lexer, bump);
    Variable::parse(&mut cursor)
}

fn bench_parse(c: &mut Criterion) {
    let mut group = c.benchmark_group("variable_parse");

    let mut bench = |id: BenchmarkId, src: &str| {
        group.bench_with_input(id, src, |b, s| {
            b.iter_batched(
                Bump::new,
                |bump| {
                    black_box(parse(black_box(s), &bump));
                },
                BatchSize::SmallInput,
            );
        });
    };

    // 1. Temel sözdizimi desenleri (sabit maliyet ve dallanma farkları)
    let patterns = [
        ("ident", "foo"),
        ("path_4", "foo::bar::baz::qux"),
        ("enum_tuple", "Option::Some(foo, bar)"),
        (
            "struct_rename",
            "User { name, age: years, email, id: user_id }",
        ),
        (
            "nested_mixed",
            "User { data: Some((foo, Address { city, country })) }",
        ),
    ];

    for (name, src) in patterns {
        bench(BenchmarkId::from_parameter(name), src);
    }

    // 2. Derinlik ölçeklemesi (recursive parse maliyeti)
    for depth in [4, 16, 64] {
        let src = format!("{}foo{}", "(".repeat(depth), ")".repeat(depth));
        bench(BenchmarkId::new("depth", depth), &src);
    }

    // 3. Genişlik ölçeklemesi (liste/alan ayrıştırma maliyeti)
    for count in [4, 16, 64] {
        let fields = (0..count)
            .map(|i| format!("f{i}"))
            .collect::<Vec<_>>()
            .join(", ");

        bench(
            BenchmarkId::new("wide_tuple", count),
            &format!("({fields})"),
        );
        bench(
            BenchmarkId::new("wide_struct", count),
            &format!("User {{ {fields} }}"),
        );
    }

    group.finish();
}

criterion_group!(benches, bench_parse);
criterion_main!(benches);
