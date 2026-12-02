fn main() {
    let input = include_str!("input.txt");
    let ids: Vec<usize> = input.lines().map(|line| line.parse().unwrap()).collect();

    let max = *ids.iter().max().unwrap();
    let mut id_to_count = vec![0_u32; max as usize + 1];
    for id in ids {
        id_to_count[id as usize] += 1;
    }

    let mut top3 = [(0_usize, 0_u32); 3];
    for (id, count) in id_to_count.iter().enumerate() {
        if *count > top3[2].1 {
            top3[2] = (id, *count);
            if top3[2].1 > top3[1].1 {
                top3.swap(2, 1);
                if top3[1].1 > top3[0].1 {
                    top3.swap(1, 0);
                }
            }
        }
    }

    println!("{}", top3[0].0 * top3[1].0 * top3[2].0);
}
