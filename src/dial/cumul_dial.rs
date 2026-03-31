use crate::dial::parse_dial::RowDial;


#[derive(Debug)]
#[derive(PartialEq)]
pub struct Counter {
    counter: i64,
}

impl Counter {
    pub fn new(counter: i64) -> Self { Self { counter } }

    pub fn increment(&mut self) { self.counter += 1; }

    pub fn n_increment(&mut self, n: i64) { self.counter += n; }

    pub fn get_count(&self) -> i64 { self.counter }
}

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

    pub fn count_n_limit(&self, x: i64) -> i64 {
        if x > self.limit_up {
            //println!("{}", other_dial_value / self.limit_up);
            x / self.limit_up
        }
        else if x < -self.limit_up {
            //println!("{}", -other_dial_value / self.limit_up);
            -x / self.limit_up
        }else if x.abs() == self.limit_up {
            1
        }
        else {
            0
        }
    }

    pub fn get_move(&self, x: i64) -> i64 {
        x % self.limit_up
    }

    pub fn add_int(&self, first_value: i64, other_dial_value: i64, counter: &mut Counter) -> i64 {


        let n_trough_rot_higher_than_100 = self.count_n_limit(other_dial_value);

        let move_r_or_l: i64 = other_dial_value % self.limit_up;

        let trough_0 = if (
            first_value + move_r_or_l > self.limit_up
        ) | (first_value > self.limit_down) & (first_value + move_r_or_l < self.limit_down) {
            1i64
        } else {0};

        let current = (first_value + move_r_or_l).rem_euclid(self.limit_up);

        if current == 0 {
            counter.n_increment(n_trough_rot_higher_than_100 + trough_0 + 1);
        } else {
            counter.n_increment(n_trough_rot_higher_than_100 + trough_0);
        }
        current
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
        let c: Counter = Counter::new(0);
        let dial = CumulDial::default_new(2);
        let other_value: i64 = -4;
        let wanted_dial = CumulDial::default_new(98);
        assert_eq!(dial.add(other_value), wanted_dial);
    }

    #[test]
    fn test_add_cumul_lower_low_bound_dial_mut() {
        let mut c: Counter = Counter::new(0);
        let dial = CumulDial::default_new(2);
        assert_eq!(dial.add_int(2, -4, &mut c), 98);
        assert_eq!(c.get_count(), 1);
    }

    #[test]
    fn test_add_cumul_lower_low_bound_dial_mut2() {
        let mut c: Counter = Counter::new(0);
        let dial = CumulDial::default_new(0);
        assert_eq!(dial.add_int(52, 48, &mut c), 0);
        assert_eq!(c.get_count(), 1);
    }

    #[test]
    fn test_add_cumul_lower_low_bound_dial_mut3() {
        let mut c: Counter = Counter::new(0);
        let dial = CumulDial::default_new(2);
        assert_eq!(dial.add_int(2, -7, &mut c), 95);
        assert_eq!(c.get_count(), 1);
    }

    #[test]
    fn test_add_cumul_lower_low_bound_dial_mut4() {
        let mut c: Counter = Counter::new(0);
        let dial = CumulDial::default_new(2);
        assert_eq!(dial.add_int(2, 4, &mut c), 6);
        assert_eq!(c.get_count(), 0);
    }

    #[test]
    fn test_add_cumul_lower_low_bound_dial_mut5() {
        let mut c: Counter = Counter::new(0);
        let dial = CumulDial::default_new(2);
        assert_eq!(dial.add_int(2, 304, &mut c), 6);
        assert_eq!(c.get_count(), 3);
    }

    #[test]
    fn test_add_cumul_lower_low_bound_dial_mut6() {
        let mut c: Counter = Counter::new(0);
        let dial = CumulDial::default_new(2);
        assert_eq!(dial.add_int(57, 360, &mut c), 17);
        assert_eq!(c.get_count(), 4);
    }

    #[test]
    fn test_add_cumul_lower_low_bound_dial_mut7() {
        let mut c: Counter = Counter::new(0);
        let dial = CumulDial::default_new(2);
        assert_eq!(dial.add_int(2, -360, &mut c), 42);
        assert_eq!(c.get_count(), 4);
    }

    #[test]
    fn test_add_cumul_lower_low_bound_dial_mut8() {
        let mut c: Counter = Counter::new(0);
        let dial = CumulDial::default_new(2);
        assert_eq!(dial.add_int(70, -360, &mut c), 10);
        assert_eq!(c.get_count(), 3);
    }

    #[test]
    fn test_count_n_limit() {
        let dial = CumulDial::default_new(0);
        assert_eq!(dial.count_n_limit(2), 0);
        assert_eq!(dial.count_n_limit(917), 9);
        assert_eq!(dial.count_n_limit(-889), 8);
        assert_eq!(dial.count_n_limit(100), 1);
        assert_eq!(dial.count_n_limit(-100), 1);
        assert_eq!(dial.count_n_limit(-300), 3);

    }

    #[test]
    fn test_on_vector() {
        let vec: Vec<i64> = vec![98, -100, 40];
        let mut c: Counter = Counter::new(0);
        let cumul_dial = CumulDial::default_new(0);
        let a: Vec<i64> = vec.iter().scan(0i64, |acc, m| {
            *acc = cumul_dial.add_int(*acc, *m, &mut c);
            Some(*acc)
        }).collect();
        assert_eq!(c.get_count(), 2);
        println!("#{}", c.get_count());
    }

    #[test]
    fn test_on_vector2() {
        let vec: Vec<i64> = vec![98, -100, 40];
        let mut c: Counter = Counter::new(0);
        let cumul_dial = CumulDial::default_new(0);
        let a: Vec<i64> = vec.iter().scan(50i64, |acc, m| {
            *acc = cumul_dial.add_int(*acc, *m, &mut c);
            Some(*acc)
        }).collect();
        assert_eq!(c.get_count(), 2);
        println!("#{}", c.get_count());
    }

    #[test]
    fn test_on_vector3() {
        // 50 + 98 = 48 +1, 48 - 100 = 48, +2, 48 - 300 = 48, +5, 48+52 = 0, +6
        let vec: Vec<i64> = vec![98, -100, 40, -300, 52];
        let mut c: Counter = Counter::new(0);
        let cumul_dial = CumulDial::default_new(0);
        let a: Vec<i64> = vec.iter().scan(50i64, |acc, m| {
            *acc = cumul_dial.add_int(*acc, *m, &mut c);
            Some(*acc)
        }).collect();
        assert_eq!(c.get_count(), 6);
        println!("#{}", c.get_count());
    }

    #[test]
    fn test_on_vector4() {
        // L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82
        // 50-68 = 82, +1 | 82-30=52, +1 | 52+48=100, +2 | 0-5 = 95, +2 | 95+60 = 55, +3 | 0, +4 | 99, +4 | 0, +5 | 14, +5 | +6
        let vec: Vec<i64> = vec![-68, -30, 48, -5, 60, -55, -1, -99, 14, -82];
        let mut c: Counter = Counter::new(0);
        let cumul_dial = CumulDial::default_new(0);
        let a: Vec<i64> = vec.iter().scan(50i64, |acc, m| {
            *acc = cumul_dial.add_int(*acc, *m, &mut c);
            Some(*acc)
        }).collect();
        assert_eq!(c.get_count(), 6);
        println!("#{}", c.get_count());
    }
}