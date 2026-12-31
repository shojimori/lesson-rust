/// 向きを区別しない長方形。
pub struct Rectangle {
    short: u32,
    long: u32,
}

impl Rectangle {
    /// 二辺の長さから長方形を作る。長さ 0 の辺も許す。
    ///
    /// ```
    /// use lesson_08_modules_and_tests::Rectangle;
    ///
    /// let rect = Rectangle::new(0, 6);
    /// assert_eq!(rect.area(), 0);
    /// ```
    pub fn new(a: u32, b: u32) -> Self {
        let (short, long) = ordered_sides(a, b);
        Self { short, long }
    }

    /// 二辺の長さの積を面積として返す。
    ///
    /// ```
    /// use lesson_08_modules_and_tests::Rectangle;
    ///
    /// assert_eq!(Rectangle::new(8, 6).area(), 48);
    /// ```
    pub fn area(&self) -> u64 {
        u64::from(self.short) * u64::from(self.long)
    }

    /// 二辺の長さの和の 2 倍を周長として返す。
    ///
    /// ```
    /// use lesson_08_modules_and_tests::Rectangle;
    ///
    /// assert_eq!(Rectangle::new(8, 6).perimeter(), 28);
    /// ```
    pub fn perimeter(&self) -> u64 {
        2 * (u64::from(self.short) + u64::from(self.long))
    }
}

fn ordered_sides(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}

#[cfg(test)]
mod tests {
    use super::{ordered_sides, Rectangle};

    #[test]
    fn orders_sides_in_either_direction() {
        assert_eq!(ordered_sides(8, 6), (6, 8));
        assert_eq!(ordered_sides(6, 8), (6, 8));
    }

    #[test]
    fn stores_shorter_side_first() {
        let rect = Rectangle::new(8, 6);
        assert_eq!((rect.short, rect.long), (6, 8));
    }
}
