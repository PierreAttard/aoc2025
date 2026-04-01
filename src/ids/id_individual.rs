

#[derive(Debug)]
#[derive(PartialEq)]
pub struct Id {
    id: String,
}


impl Id {
    pub fn new(id: String) -> Id {
        Id { id: id }
    }

    pub fn to_int(&self) -> i64 { self.id.parse().unwrap() }

    fn size(&self) -> usize { self.id.len() }

    fn is_even(&self) -> bool { self.size() % 2 == 0}

    fn is_same_two_parts(&self) -> bool {
        if !self.is_even() {false}
        else {
            let s = self.size();
            let half = s / 2;
            let (begin, end) = self.id.split_at(half);
            begin.eq(end)
        }
    }

    fn store_if_is_same_parts(&self, n: usize) -> bool {
        let size_part: usize = self.size() / n;
        let mut i = 0;
        let first_part = self.id.split_at(size_part).0;
        let mut vec_is_same: Vec<bool> = vec![false; n];
        while i < n {
            let part_to_study = self.id.split_at(size_part * i).1;
            let t = part_to_study.split_at(size_part).0;
            vec_is_same[i] = t.eq(first_part);
            i += 1;
        }
        vec_is_same.iter().all(|x| *x == true)
    }

    fn has_same_different_parts(&self) -> bool {
        for n in 2..self.size() {
            if self.size() % n != 0 {continue}
            else {
                if self.store_if_is_same_parts(n) {return true;}
            }
        }
        false
    }

    fn all_same_char(&self) -> bool {
        let first_chart = self.id.chars().nth(0).unwrap();
        self.id.chars().all(|c| c == first_chart)
    }

    pub fn is_wrong_id(&self) -> bool {
        if self.id.len() == 1 { false }
        else if self.has_same_different_parts() { true }
        else if self.all_same_char() { true }
        else { false }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_int() {
        let id = Id::new(String::from("1240"));
        assert_eq!(id.to_int(), 1240);
    }

    #[test]
    #[should_panic(expected="ParseIntError")]
    fn test_to_int_crash() {
        let id = Id::new(String::from("test"));
        id.to_int();
    }

    #[test]
    fn test_size() {
        let id = Id::new(String::from("1240"));
        assert_eq!(id.size(), 4);
    }

    #[test]
    fn test_is_even() {
        let id = Id::new(String::from("1240"));
        assert_eq!(id.is_even(), true);
    }

    #[test]
    fn test_is_odd() {
        let id = Id::new(String::from("124"));
        assert_eq!(id.is_even(), false);
    }

    #[test]
    fn test_is_same_tow_parts_eq() {
        let id = Id::new(String::from("1212"));
        assert_eq!(id.is_same_two_parts(), true);
    }

    #[test]
    fn test_is_same_tow_parts_not_eq() {
        let id = Id::new(String::from("1213"));
        assert_eq!(id.is_same_two_parts(), false);
    }


    #[test]
    fn test_is_same_tow_parts_odd() {
        let id = Id::new(String::from("121"));
        assert_eq!(id.is_same_two_parts(), false);
    }

    #[test]
    fn test_is_same_all_chars() {
        let id = Id::new(String::from("111"));
        assert_eq!(id.all_same_char(), true);
    }

    #[test]
    fn test_is_not_same_all_chars() {
        let id = Id::new(String::from("121"));
        assert_eq!(id.all_same_char(), false);
    }

    #[test]
    fn test_has_same_different_parts() {
        let id = Id::new(String::from("121121121"));
        assert_eq!(id.has_same_different_parts(), true);
    }

    #[test]
    fn test_has_same_different_parts2() {
        let id = Id::new(String::from("1231121121"));
        assert_eq!(id.has_same_different_parts(), false);
    }

    #[test]
    fn test_has_same_different_parts3() {
        let id = Id::new(String::from("1212121212121212"));
        assert_eq!(id.has_same_different_parts(), true);
    }

    #[test]
    fn test_has_same_different_parts4() {
        let id = Id::new(String::from("11112"));
        assert_eq!(id.has_same_different_parts(), false);
    }

    #[test]
    fn test_has_same_different_parts5() {
        let id = Id::new(String::from("11111"));
        assert_eq!(id.has_same_different_parts(), false);
    }

    #[test]
    fn test_is_wrong_id_0() {
        let id = Id::new(String::from("121121121"));
        assert_eq!(id.is_wrong_id(), true);
    }

    #[test]
    fn test_is_wrong_id_1() {
        let id = Id::new(String::from("1231121121"));
        assert_eq!(id.is_wrong_id(), false);
    }

    #[test]
    fn test_is_wrong_id_2() {
        let id = Id::new(String::from("1212121212121212"));
        assert_eq!(id.is_wrong_id(), true);
    }

    #[test]
    fn test_is_wrong_id_2_bis() {
        let id = Id::new(String::from("1212121212"));
        assert_eq!(id.is_wrong_id(), true);
    }

    #[test]
    fn test_is_wrong_id_3() {
        let id = Id::new(String::from("11112"));
        assert_eq!(id.is_wrong_id(), false);
    }

    #[test]
    fn test_is_wrong_id_4() {
        let id = Id::new(String::from("11111"));
        assert_eq!(id.is_wrong_id(), false);
    }

    #[test]
    fn test_is_wrong_id_5() {
        let id = Id::new(String::from("888"));
        assert_eq!(id.is_wrong_id(), true);
    }

    #[test]
    fn test_is_wrong_id_6() {
        let id = Id::new(String::from("1"));
        assert_eq!(id.is_wrong_id(), true);
    }

    #[test]
    fn test_is_wrong_id_real() {
        let id = Id::new(String::from("7777742220"));
        assert_eq!(id.is_wrong_id(), false);
    }
}