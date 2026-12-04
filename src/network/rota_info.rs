#[derive(Debug, Clone, Copy)]
pub struct RotaInfo {
    pub distance: f64,
    pub capacity: f64,
}

impl RotaInfo {
    pub fn new(distance: f64, capacity: f64) -> Self {
        Self { distance, capacity }
    }
}

impl PartialEq for RotaInfo {
    fn eq(&self, other: &Self) -> bool {
        self.distance == other.distance
    }
}

impl PartialOrd for RotaInfo {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.distance.partial_cmp(&other.distance)
    }
}
