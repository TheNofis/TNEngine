#[derive(Default)]
pub struct Count(u32);

impl Count {
    pub fn increment(&mut self, step: u32) {
        self.0 = self.0.saturating_add(step);
    }

    pub fn value(&self) -> u32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn count_saturates() {
        let mut count = Count::default();
        count.increment(5);
        assert_eq!(count.value(), 5);
        count.increment(u32::MAX);
        assert_eq!(count.value(), u32::MAX);
    }
}
