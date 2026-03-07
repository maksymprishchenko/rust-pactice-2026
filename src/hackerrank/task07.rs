#[allow(dead_code)]
fn gcd(mut a: i32, mut b: i32) -> i32 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}

#[allow(dead_code)]
fn lcm(a: i32, b: i32) -> i32 {
    if a == 0 || b == 0 {
        0
    } else {
        (a * b) / gcd(a, b)
    }
}

#[allow(dead_code)]
pub fn get_total_x(a: &[i32], b: &[i32]) -> i32 {
    if a.is_empty() || b.is_empty() {
        return 0;
    }

    let lcm_a = a.iter().fold(1, |acc, &x| lcm(acc, x));
    let gcd_b = b.iter().fold(b[0], |acc, &x| gcd(acc, x));

    if lcm_a > gcd_b || lcm_a == 0 {
        return 0;
    }

    (1..=(gcd_b / lcm_a))
        .filter(|&m| gcd_b % (m * lcm_a) == 0)
        .count() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_standard_case() {
        let a = [2, 4];
        let b = [16, 32, 96];
        assert_eq!(get_total_x(&a, &b), 3);
    }

    #[test]
    fn test_edge_case() {
        let a = [3, 4];
        let b = [24, 48];
        assert_eq!(get_total_x(&a, &b), 2);
    }
}