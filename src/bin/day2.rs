use aoc2025::ids::parse_ids::IdStr;
use aoc2025::ids::ids_cont::IdCont;

#[tokio::main]
async fn main() {
    println!("Hello, world!");
    let url: &str = "https://adventofcode.com/2025/day/2/input";
    let result = aoc2025::reader::reader_url::load_url(&url).await;
    let result: String = result.expect("Error").split("\n").nth(0).unwrap().to_string();
    let vec_ids = result.split(",").map(|id| {
        IdStr::new(String::from(id))
    }).collect::<Vec<IdStr>>();
    let sum_wrong_id: i64 = vec_ids.into_iter().map(|id_str: IdStr| {
        let id_cont = IdCont::new_from_ids(id_str);
        id_cont.sum_wrong_ids()
    }).sum();

    println!("Sum of wrong ids: {}", sum_wrong_id);
}


// 53481866182 too high
// 53481866137