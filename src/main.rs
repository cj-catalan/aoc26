mod days;
mod bench;
mod printing;

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<String>>();

    if args.is_empty() {
        printing::print_all();
    } else if args[0] == "bench" {
        if args.len() == 1 {
            bench::bench_all();
        } else {
            bench::bench(&args[1..]);
        }
    } else {
        printing::print_answers(&args);
    }
}
