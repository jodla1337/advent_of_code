fn main() {
    let input = include_str!("../input");

    let mut sum_of_shortest = 0;

    for line in input.trim().split_whitespace() {
        sum_of_shortest += shortest_instruction_of(line);
    }
    println!("Sum of shortest instructions: {sum_of_shortest}");

    let shortest_large_barcode = shortest_instruction_of(&input.trim().replace('\n', ""));
    println!("Shortest instruction of a large barcode: {shortest_large_barcode}");
}

fn shortest_instruction_of(barcode: &str) -> usize {
    let mut shortest_instruction = barcode.len();
    'chunk_size: for chunk_size in 1..barcode.len() {
        let mut instruction = vec!['?'; chunk_size];
        for (i, ch) in barcode
            .chars()
            .enumerate()
            .filter_map(|(i, ch)| (ch != '?').then_some((i % chunk_size, ch)))
        {
            let instr_place = instruction.get_mut(i).expect(
                "i < instruction.len() because i % chunk_size && chunk_size == instruction.len()",
            );
            if *instr_place != '?' && *instr_place != ch {
                continue 'chunk_size;
            }
            *instr_place = ch;
        }
        shortest_instruction = chunk_size;
        break;
    }
    shortest_instruction
}
