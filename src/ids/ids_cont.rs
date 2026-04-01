
use crate::ids;
use ids::parse_ids::IdStr;
use ids::id_individual::Id;

pub struct IdCont {
    ids: Vec<i64>,
}

impl IdCont {

    pub fn new(ids: Vec<i64>) -> IdCont { IdCont { ids } }
    pub fn new_from_ids(ids: IdStr) -> IdCont { IdCont::new(ids.to_vec()) }

    pub fn sum_wrong_ids(&self) -> i64 {
        self.ids.iter().map(|id| {
            let id = Id::new(id.to_string());
            if id.is_wrong_id() {
                id.to_int()
            } else {0}
        }).sum()
    }


}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum(){
        let id = IdStr::new(String::from("11-22"));
        let id_cont = IdCont::new_from_ids(id);
        assert_eq!(id_cont.sum_wrong_ids(), 33);
    }

    #[test]
    fn test_sum_0(){
        let id = IdStr::new(String::from("112-200"));
        let id_cont = IdCont::new_from_ids(id);
        assert_eq!(id_cont.sum_wrong_ids(), 0);
    }
}