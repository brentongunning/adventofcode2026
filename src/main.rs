fn main() {
    let input = include_str!("input.txt");
    let lines: Vec<u32> = input.lines().map(|line| line.parse().unwrap()).collect();

    println!("{:?}", lines);
}
