fn main() {
    let first_argument = std::env::args().nth(1);
    let second_argument = std::env::args().nth(2);

    let first_argument: String = match first_argument {
        Some(content) => content,
        None => panic!(),
    };
    let second_argument: usize = match second_argument {
        Some(content) => {
            let content: usize = content.trim().parse().expect("invalid number");
            content
        }
        None => panic!(),
    };

    let argument_char = first_argument.chars().next().unwrap();

    let mut sequence: Vec<char> = vec![' '; second_argument];
    let sequence_index = (sequence.len() as f64 / 2.0).ceil() as usize;
    let mut y = 0;
    for _elements in 0..(sequence.len() - 0) {
        let n_minus: usize = sequence_index - y;
        let n_plus: usize = sequence_index + y;
        if n_plus < sequence.len() {
            sequence[n_plus] = argument_char;
        } else {
            break;
        }
        sequence[n_minus] = argument_char;
        y += 1;
        //println!("{:?}", sequence);
        let mut seed: u8 = 40;

        let colored_line: String = sequence
            .clone()
            .into_iter()
            .map(|ch| {
                seed = seed.wrapping_add(53);
                let r: u8 = seed;
                let g: u8 = seed.wrapping_mul(3);
                let b: u8 = seed.wrapping_add(110);

                format!("\x1b[38;2;{r};{g};{b}m{ch}\x1b[0m")
            })
            .collect();

        println!("{colored_line}");
    }
}
