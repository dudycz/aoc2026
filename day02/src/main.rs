use std::fs::read_to_string;

const WAYPOINTS: &str = "roygbv";
const WAYPOINTS_REV: &str = "rvbgyo";
const WHEEL_SIZE: i32 = WAYPOINTS.len() as i32;

fn to_index(c: char) -> i32 {
    WAYPOINTS.find(c).unwrap() as i32
}

fn distance(cur: i32, dst: i32) -> i32 {
    (dst - cur - 1).rem_euclid(WHEEL_SIZE) + 1
}

fn execute(program: &str) -> i32 {
    program
        .lines()
        .flat_map(|s| s.chars())
        .scan(0, |cur, c| {
            let dst = to_index(c);
            let distance = distance(*cur, dst);
            *cur = dst;
            Some(distance)
        })
        .sum()
}

fn execute_ext(program: &str) -> i32 {
    let program_ext: String = WAYPOINTS_REV
        .chars()
        .flat_map(|c| std::iter::repeat_n(c, program.chars().filter(|&x| x == c).count()))
        .collect();

    execute(&program_ext)
}

fn main() {
    let program = read_to_string("input.txt").unwrap();    
    dbg!(execute(&program));
    dbg!(execute_ext(&program));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set() {
        assert_eq!(execute("obbvb"), 16);
        assert_eq!(execute("roygbv"), 11);
        assert_eq!(execute("vbgyor"), 30);
        assert_eq!(execute("vvvvvv"), 35);
    }

        #[test]
    fn test_ext() {
        assert_eq!(execute_ext("rybryb"), 32);
        assert_eq!(execute_ext("vrvbvg"), 33);
        assert_eq!(execute_ext("groovyyoyo"), 55);
        assert_eq!(execute_ext("roygbvroygbvroygbv"), 103);
    }
}
