

#[derive(Debug)]
pub struct RowDial {
    row: String
}

impl RowDial {

    pub fn new(row: String) -> Self { Self { row } }

    fn get_sign(&self) -> Result<i64, String> {
        let first = self.row.chars().nth(0);

        // .expect(&format!("Error first character: {:?}", self.row));
        let sign: Result<i64, String> = match first {
            Some('L') => Ok(-1),
            Some('R') => Ok(1),
            _ => Err(format!("Error: fc, '{}', lc", self.row))
        };
        sign
    }

    fn get_nb(&self) -> i64 {
        self.row[1..].parse().expect("Nombre invalide")
    }
    pub fn parse_move(&self) -> i64 {
        let sign = self.get_sign();
        let nb_move = self.get_nb();
        let sign = match sign {
            Ok(sign) => sign,
            Err(e) => panic!("{}", e)
        };
        sign * nb_move
    }

    pub fn is_valid(&self) -> bool {
        match self.get_sign() {
            Ok(_) => true,
            Err(_) => false,
        }
    }
}



#[cfg(test)]
mod tests {

    use super::*;


    #[test]
    fn test_left_row() {
        let left_row: RowDial = RowDial::new("L21".to_string());

        assert_eq!(left_row.get_sign().unwrap(), -1);
        assert_eq!(left_row.get_nb(), 21);
        assert_eq!(left_row.parse_move(), -21);
    }

    #[test]
    fn test_right_row() {
        let left_row: RowDial = RowDial::new("R3".to_string());

        assert_eq!(left_row.get_sign().unwrap(), 1);
        assert_eq!(left_row.get_nb(), 3);
        assert_eq!(left_row.parse_move(), 3);
    }

    #[test]
    #[should_panic]
    fn test_wrong_row() {
        let wrong_row: RowDial = RowDial::new("t3".to_string());
        wrong_row.parse_move();
    }

    #[test]
    fn test_is_valid() {
        let wrong_row: RowDial = RowDial::new("".to_string());
        assert_eq!(wrong_row.is_valid(), false);
    }


}