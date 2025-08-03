/// Returns the minimum value from a vector of f64 values.
pub fn min(data: Vec<f64>) -> f64 {
  data.into_iter().fold(f64::INFINITY, f64::min)
}

/// Returns the maximum value from a vector of f64 values.
pub fn max(data: Vec<f64>) -> f64 {
  data.into_iter().fold(f64::NEG_INFINITY, f64::max)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_min() {
    assert_eq!(min(vec![1.0, 2.0, 3.0]), 1.0);
    assert_eq!(min(vec![-1.0, -2.0, -3.0]), -3.0);
    assert_eq!(min(vec![5.0]), 5.0);
  }

  #[test]
  fn test_max() {
    assert_eq!(max(vec![1.0, 2.0, 3.0]), 3.0);
    assert_eq!(max(vec![-1.0, -2.0, -3.0]), -1.0);
    assert_eq!(max(vec![5.0]), 5.0);
  }
}
