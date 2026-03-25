use crate::dial::parse_dial::RowDial;

#[derive(Debug)]
#[derive(PartialEq)]
pub struct CumulDial {
    value: i64,
    limit_up: i64,
    limit_down: i64,
}


impl CumulDial{

    pub fn new(value: i64, limit_up: i64, limit_down: i64) -> Self {
        Self {value, limit_up, limit_down}
    }

    pub fn default_new(value: i64) -> Self {
        let limit_up: i64 = 100i64;
        let limit_down: i64 = 0i64;
        Self {value, limit_up, limit_down}
    }

    pub fn add(&self, other_dial_value: i64) -> Self {
        let new_value = self.value + other_dial_value;
        let value_with_bound = if new_value > self.limit_up {
            new_value - self.limit_up
        }
        else if new_value < self.limit_down { self.limit_up + new_value }
        else { new_value };
        Self::new(value_with_bound, self.limit_up, self.limit_down)
    }

    pub fn add_int(&self, first_value: i64, other_dial_value: i64) -> i64 {
        let new_value = first_value + other_dial_value;
        let value_with_bound = if new_value > self.limit_up || new_value < self.limit_down {
            println!("{}", new_value.rem_euclid(self.limit_up));
            new_value.rem_euclid(self.limit_up)
        }
        else if new_value == self.limit_up { 0i64 }
        else { new_value };
        value_with_bound
    }

    pub fn get_value(&self) -> i64{ self.value}
}


#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn test_add_cumul_dial() {
        let dial = CumulDial::default_new(1);
        let other_value: i64 = 17;
        let wanted_dial = CumulDial::default_new(18);
        assert_eq!(dial.add(other_value), wanted_dial);
    }

    #[test]
    fn test_add_cumul_over_upper_bound_dial() {
        let dial = CumulDial::default_new(98);
        let other_value: i64 = 4;
        let wanted_dial = CumulDial::default_new(2);
        assert_eq!(dial.add(other_value), wanted_dial);
    }

    #[test]
    fn test_add_cumul_lower_low_bound_dial() {
        let dial = CumulDial::default_new(2);
        let other_value: i64 = -4;
        let wanted_dial = CumulDial::default_new(98);
        assert_eq!(dial.add(other_value), wanted_dial);
    }

    #[test]
    fn test_add_cumul_lower_low_bound_dial_mut() {
        let dial = CumulDial::default_new(2);
        assert_eq!(dial.add_int(2, -4), 98);
    }

    #[test]
    fn test_add_cumul_lower_low_bound_dial_mut2() {
        let dial = CumulDial::default_new(0);
        assert_eq!(dial.add_int(52, 48), 0);
    }

    #[test]
    fn test_add_cumul_lower_low_bound_dial_mut3() {
        let dial = CumulDial::default_new(2);
        assert_eq!(dial.add_int(2, -7), 95);
    }
}