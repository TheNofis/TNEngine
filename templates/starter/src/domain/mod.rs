/// Значение счётчика и один доступный возврат после обнуления.
#[derive(Default)]
pub struct Count {
    value: u32,
    previous: Option<u32>,
}

impl Count {
    /// Прибавляет шаг без переполнения. Новый подсчёт завершает возможность возврата.
    pub fn increment(&mut self, step: u32) {
        self.value = self.value.saturating_add(step);
        self.previous = None;
    }

    /// Текущее значение.
    pub fn value(&self) -> u32 {
        self.value
    }

    /// Запоминает счёт до следующего увеличения или восстановления.
    pub fn clear(&mut self) {
        if self.value > 0 {
            self.previous = Some(std::mem::take(&mut self.value));
        }
    }

    /// Последнее обнулённое значение, пока возможен возврат.
    pub fn previous(&self) -> Option<u32> {
        self.previous
    }

    /// Восстанавливает счёт, если он ещё не начат заново.
    pub fn restore(&mut self) {
        if let Some(previous) = self.previous.take() {
            self.value = previous;
        }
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

    #[test]
    fn clearing_can_be_undone_until_the_next_count() {
        let mut count = Count::default();
        count.clear();
        assert_eq!(count.previous(), None);
        count.increment(5);
        count.increment(1);
        count.clear();
        count.clear();
        assert_eq!(count.previous(), Some(6));
        assert_eq!(count.value(), 0);
        count.restore();
        assert_eq!(count.value(), 6);
        assert_eq!(count.previous(), None);
        count.clear();
        count.increment(1);
        count.restore();
        assert_eq!(count.value(), 1);
        assert_eq!(count.previous(), None);
    }
}
