use {
    bumpalo::Bump,
    criterion::{BatchSize, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main},
    lexer::Lexer,
    parser::parse::Expr,
    std::hint::black_box,
    tools::cursor::Cursor,
};

const MIXED_CORPUS: &[&[u8]] = &[
    b"x",
    b"10",
    b"a + b * 10",
    b"-k + *b * &a",
    b"!(a + b) & 1",
    b"a.b.c.1.x",
    b"a[0]() * 10",
    b"a(l, v, -k, *b, &a * *b)",
    b"(a + b) * (c + t) & (x + 1)",
    b"a.b[x](k, v).c.0(1, 10)",
    b"-!(*&a + -t) & b[0]",
    b"-(!(a(l, v, -k, *b, &a * *b )[x], x + -t)(a.b.c.1.x + a[0]() * 10)) & 1",
];

const IDENTS: [&str; 8] = ["a", "b", "c", "k", "l", "t", "v", "x"];

fn build_precedence_chain(terms: usize) -> String {
    const OPS: [&str; 3] = [" + ", " * ", " & "];
    let mut s = String::with_capacity(terms * 6);
    s.push_str(IDENTS[0]);
    for i in 1..terms {
        s.push_str(OPS[i % OPS.len()]);
        match i % 9 {
            0 => s.push('-'),
            3 => s.push('*'),
            6 => s.push('&'),
            _ => {}
        }
        s.push_str(IDENTS[i % IDENTS.len()]);
    }
    s
}

fn build_postfix_chain(steps: usize) -> String {
    let mut s = String::with_capacity(steps * 12);
    s.push('a');
    for i in 0..steps {
        match i % 4 {
            0 => s.push_str(".b.c"),
            1 => s.push_str("[x + 1]"),
            2 => s.push_str("(l, -k, *b)"),
            _ => s.push_str(".0.x"),
        }
    }
    s
}

fn build_deep_nesting(depth: usize) -> String {
    let mut s = String::with_capacity(depth * 3 + 8);
    for i in 0..depth {
        match i % 3 {
            0 => s.push_str("-("),
            1 => s.push_str("!("),
            _ => s.push('('),
        }
    }
    s.push_str("*b + &a");
    for _ in 0..depth {
        s.push(')');
    }
    s
}

#[inline(always)]
fn parse_one(src: &[u8], bump: &Bump) {
    let lexer = unsafe { Lexer::new(black_box(src)).unwrap_unchecked() };
    let mut cursor = Cursor::<false>::new(lexer, bump);
    black_box(Expr::parse(&mut cursor));
}

fn sanity_check(inputs: &[&[u8]]) {
    let bump = Bump::with_capacity(64 * 1024);
    for &src in inputs {
        let lexer = Lexer::new(src).expect("lexer benchmark girdisinde hata verdi");
        let mut cursor = Cursor::<false>::new(lexer, &bump);
        let _expr = Expr::parse(&mut cursor);
    }
}

fn benchmark_expr_profiles(c: &mut Criterion) {
    let precedence = build_precedence_chain(256);
    let postfix = build_postfix_chain(64);
    let nested = build_deep_nesting(32);

    sanity_check(MIXED_CORPUS);
    sanity_check(&[precedence.as_bytes(), postfix.as_bytes(), nested.as_bytes()]);

    let mut group = c.benchmark_group("expr_parse_profiles");

    let corpus_bytes: usize = MIXED_CORPUS.iter().map(|s| s.len()).sum();
    let mut warm_bump = Bump::with_capacity(256 * 1024);

    group.throughput(Throughput::Bytes(corpus_bytes as u64));
    group.bench_function("mixed_corpus/warm_arena", |b| {
        b.iter(|| {
            warm_bump.reset();
            for &src in MIXED_CORPUS {
                parse_one(src, &warm_bump);
            }
        });
    });
    group.bench_function("mixed_corpus/cold_arena", |b| {
        b.iter_batched(
            Bump::new,
            |bump| {
                for &src in MIXED_CORPUS {
                    parse_one(src, &bump);
                }
                bump
            },
            BatchSize::SmallInput,
        );
    });

    let profiles: [(&str, &[u8]); 3] = [
        ("precedence_chain_256", precedence.as_bytes()),
        ("postfix_chain_64", postfix.as_bytes()),
        ("deep_nesting_32", nested.as_bytes()),
    ];

    for (name, bytes) in profiles {
        group.throughput(Throughput::Bytes(bytes.len() as u64));
        group.bench_with_input(BenchmarkId::new("stress", name), bytes, |b, src| {
            b.iter(|| {
                warm_bump.reset();
                parse_one(src, &warm_bump);
            });
        });
    }

    group.finish();
}

fn benchmark_expr_scaling(c: &mut Criterion) {
    let mut group = c.benchmark_group("expr_parse_scaling");
    let mut bump = Bump::with_capacity(1024 * 1024);

    for &terms in &[16usize, 128, 512, 2048] {
        let input = build_precedence_chain(terms);
        let bytes = input.as_bytes();
        sanity_check(&[bytes]);

        group.throughput(Throughput::Bytes(bytes.len() as u64));
        group.bench_with_input(
            BenchmarkId::new("precedence_terms", terms),
            bytes,
            |b, src| {
                b.iter(|| {
                    bump.reset();
                    parse_one(src, &bump);
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, benchmark_expr_profiles, benchmark_expr_scaling);
criterion_main!(benches);
