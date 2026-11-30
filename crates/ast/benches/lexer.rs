use {
    ast::lexer::{
        BuiltinTypeKind, IdentKind, KeywordKind, Lexer, OperatorKind, PrimitiveTypeKind,
        ReservedKind,
    },
    criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main},
    std::hint::black_box,
};

fn build_token_source(repeat_n: usize) -> Vec<u8> {
    let all_tokens = OperatorKind::as_list()
        .into_iter()
        .chain(KeywordKind::as_list())
        .chain(PrimitiveTypeKind::as_list())
        .chain(BuiltinTypeKind::as_list())
        .chain(ReservedKind::as_list())
        .chain(IdentKind::as_list());

    let mut single = String::new();
    for value in all_tokens {
        single.push_str(value);
        single.push(' ');
    }

    single.repeat(repeat_n).into_bytes()
}

fn lex_all_bytes(source: &[u8]) -> usize {
    let mut lexer = unsafe { Lexer::new(black_box(source)).unwrap_unchecked() };
    let mut count = 0usize;

    loop {
        let token = lexer.next();
        black_box(token);
        if token.kind.is_eof() {
            break;
        }
        count += 1;
    }

    count
}

fn benchmark_all_known_tokens(c: &mut Criterion) {
    let repeat_n = 100;
    let source = build_token_source(repeat_n);

    let mut group = c.benchmark_group("lexer_catalog");
    group.throughput(Throughput::Bytes(source.len() as u64));

    group.bench_with_input(
        BenchmarkId::from_parameter(format!("{}x_{}B", repeat_n, source.len())),
        &source,
        |b, src| {
            b.iter(|| black_box(lex_all_bytes(src)));
        },
    );

    group.finish();
}

fn benchmark_lexer_function(c: &mut Criterion) {
    let base_source = r#"
        fn calculate_factorial(n: i64) -> i64 {
            if n <= 1 {
                return 1;
            }

            let mut result = 1;
            let mut i = 2;

            while i <= n {
                result = result * i;
                i = i + 1;
            }

            return result;
        }

        fn main() {
            let number = 10;
            let factorial_result = calculate_factorial(number);

            if factorial_result > 100 {
                print(factorial_result);
            } else {
                print(0);
            }
        }
    "#;

    let mut group = c.benchmark_group("lexer_function");

    for repeat_n in [1usize, 32, 256] {
        let source = base_source.repeat(repeat_n).into_bytes();
        group.throughput(Throughput::Bytes(source.len() as u64));

        group.bench_with_input(BenchmarkId::new("repeat", repeat_n), &source, |b, src| {
            b.iter(|| black_box(lex_all_bytes(src)));
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    benchmark_all_known_tokens,
    benchmark_lexer_function
);

criterion_main!(benches);
