use itertools::Itertools;

fn main() {
    let input = include_str!("input.txt");
    let product: u32 = input
        .lines()
        .map(|line| line.parse::<u32>().unwrap())
        .counts()
        .into_iter()
        .k_largest_by_key(3, |(_, v)| *v)
        .map(|(k, _)| k)
        .product();
    println!("{}", product);
}
