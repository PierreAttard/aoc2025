use crate::dial::parse_dial::RowDial;
use crate::dial::cumul_dial::CumulDial;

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
    let vec_cumul: Vec<i64> = vec_move.iter().scan(50i64, |acc, m| {
        *acc = cumul_dial.add_int(*acc, *m);
        Some(*acc)
    }).collect();
    let size = vec_cumul.iter().filter(|c| **c == 0).count();


    println!("{:#?}", &vec_move[100..120]);
    println!("{:#?}", &vec_cumul[100..120]);
    println!("{:#?}", size)
    // println!("{:#?}", result);
}

/*
R38 88
R2  90
L2  88
R25 13
R15 28
R9  37
L40 97
R37 34
L11 23
L16 7
L46 61
R27 38
L22 16
R36 52 13
L14 38
L39 99
L43
R22
L30
R49
R38
R38
R3
L15
R40
R19
R42
R36
L7
R41
R3
R48
L12
R11
L8
R14
R11
R50
L27
L50
R6

 */