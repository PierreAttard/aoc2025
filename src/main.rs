use crate::dial::parse_dial::RowDial;
use crate::dial::cumul_dial::{Counter, CumulDial};

mod reader;
mod dial;

#[tokio::main]
async fn main() {
    println!("Hello, world!");
    let url: &str = "https://adventofcode.com/2025/day/1/input";
    let result = reader::reader_url::load_url(&url).await;
    let result: String = result.expect("Error");
    let vec_row: Vec<RowDial> = result.split('\n').map(|s| RowDial::new(s.to_string())).collect();
    let vec_row: Vec<RowDial> = vec_row.into_iter().filter(|row_dial| row_dial.is_valid()).collect();
    let vec_move: Vec<i64> = vec_row
        .into_iter()
        .map(|row_dial| row_dial.parse_move())
        .collect();
    let cumul_dial = CumulDial::default_new(0);
    let mut counter: Counter = Counter::new(0);
    let vec_cumul: Vec<i64> = vec_move.iter().scan(50i64, |acc, m| {
        *acc = cumul_dial.add_int(*acc, *m, &mut counter);
        Some(*acc)
    }).collect();
    let size = vec_cumul.iter().filter(|c| **c == 0).count();

    println!("{:#?}", counter.get_count());
}
