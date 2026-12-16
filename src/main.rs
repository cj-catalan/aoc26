mod days;
mod printing;

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<String>>();

    if args.is_empty() {
        printing::print_all();
    } else {
        printing::print_answers(&args);
    }
}
