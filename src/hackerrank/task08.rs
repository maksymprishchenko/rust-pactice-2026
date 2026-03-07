#[allow(dead_code)]
pub fn breaking_records(scores: &[i32]) -> Vec<i32> {
    if scores.is_empty() {
        return vec![0, 0];
    }

    let initial_state = (scores[0], scores[0], 0, 0);

    let (_, _, high_counts, low_counts) = scores
        .iter()
        .skip(1)
        .fold(initial_state, |(max, min, h_count, l_count), &score| {
            let next_max = if score > max { score } else { max };
            let next_min = if score < min { score } else { min };
            
            let next_h = if score > max { h_count + 1 } else { h_count };
            let next_l = if score < min { l_count + 1 } else { l_count };

            (next_max, next_min, next_h, next_l)
        });

    vec![high_counts, low_counts]
}

#[cfg(test)]
mod tests {
    use super::breaking_records;

    #[test]
    fn test_record_breaking() {
        let scores = [10, 5, 20, 20, 4, 5, 2, 25, 1];
        assert_eq!(breaking_records(&scores), vec![2, 4]);
    }

    #[test]
    fn test_short_season() {
        let scores = [3, 4, 21, 36, 10, 28, 35, 5, 24, 42];
        assert_eq!(breaking_records(&scores), vec![4, 0]);
    }
}