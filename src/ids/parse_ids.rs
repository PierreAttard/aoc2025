

pub struct IdStr {
    id_str: String
}

impl IdStr {
    pub fn new(id_str: String) -> IdStr { IdStr { id_str } }
    
    pub fn get_id_str(&self) -> &String { &self.id_str }

    fn split(&self) -> (&str, &str) {
        let v: Vec<&str> = self.id_str.split("-").map(|s| s.trim()).collect();
        if v.len() != 2 { panic!("Wrong length: {} for char {}", v.len(), self.id_str); }
        (v[0], v[1])
    }

    pub fn to_vec(&self) -> Vec<i64> {
        let (start, end) = self.split();
        let start = start.parse::<i64>().unwrap();
        let end = end.parse::<i64>().unwrap();
        (start..=end).collect()
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split() {
        let id_str = IdStr::new("111-222".to_string());
        let (a, b) = id_str.split();
        assert_eq!(a, "111");
        assert_eq!(b, "222");
    }

    #[test]
    #[should_panic]
    fn test_split_err() {
        let id_str = IdStr::new("111-222-22".to_string());
        let (a, _b) = id_str.split();
    }

    #[test]
    #[should_panic]
    fn test_split_other_split_char() {
        let id_str = IdStr::new("111+222".to_string());
        let (a, _b) = id_str.split();
    }

    #[test]
    fn test_to_vec() {
        let id_str = IdStr::new("111-114".to_string());
        assert_eq!(id_str.to_vec(), vec![111, 112, 113, 114]);
    }
}