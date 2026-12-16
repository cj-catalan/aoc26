use aoc26::Solution;

pub struct Eleventh;

impl Solution for Eleventh {
    fn title() -> &'static str {
        "Day Eleven: Sprawling Warehouse"
    }

    fn input() -> &'static str {
        include_str!("../../input/actual/11")
    }

    fn example_input() -> &'static str {
        include_str!("../../input/example/11")
    }

    fn part_one(input: &str) -> String {
        part_one(input).to_string()
    }

    fn part_two(input: &str) -> String {
        part_two(input).to_string()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Con {
    Gr(i64),
    Le(i64)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Ins {
    Adc(i64),
    Sbc(i64),
    Cad(i64, Con),
    Csb(i64, Con)
}

impl Ins {
    fn operate(self, a: i64) -> i64 {
        match self {
            Self::Adc(n) => a + n,
            Self::Sbc(n) => n - a,
            Self::Cad(n, Con::Le(m)) if a < m => a + n,
            Self::Cad(n, Con::Gr(m)) if a > m => a + n,
            Self::Csb(n, Con::Le(m)) if a < m => n - a,
            Self::Csb(n, Con::Gr(m)) if a > m => n - a,
            _ => a
        }
    }
}

fn parse_input(input: &str) -> Vec<Ins> {
    let mut v = Vec::new();

    for line in input.trim().lines() {
        let tokens = line.split(" ").collect::<Vec<_>>();

        match tokens.as_slice() {
            [_, _, _, "+", n, _, _, "<", m] => v.push(Ins::Cad(n.parse::<i64>().unwrap(), Con::Le(m.parse::<i64>().unwrap()))),
            [_, _, _, "+", n, _, _, ">", m] => v.push(Ins::Cad(n.parse::<i64>().unwrap(), Con::Gr(m.parse::<i64>().unwrap()))),
            [_, _, n, "-", _, _, _, "<", m] => v.push(Ins::Csb(n.parse::<i64>().unwrap(), Con::Le(m.parse::<i64>().unwrap()))),
            [_, _, n, "-", _, _, _, ">", m] => v.push(Ins::Csb(n.parse::<i64>().unwrap(), Con::Gr(m.parse::<i64>().unwrap()))),
            [_, _, _, "+", n] => v.push(Ins::Adc(n.parse::<i64>().unwrap())),
            [_, _, n, "-", _] => v.push(Ins::Sbc(n.parse::<i64>().unwrap())),
            _ => panic!("Found malformed instruction in input")
        }
    }

    v
}

fn part_one(input: &str) -> i64 { 
    let instructions = parse_input(input);

    instructions.iter().fold(2026, |acc, ins| ins.operate(acc))
}

fn part_two(input: &str) -> usize { 
    let instructions = parse_input(input);

    let mut ranges = vec![Range::new(2026, 2026)];
    let mut queue = vec![];

    for ins in instructions.into_iter().rev() {
        match ins {
            Ins::Adc(n) => ranges.iter_mut().for_each(|range| range.add(n)),
            Ins::Sbc(n) => ranges.iter_mut().for_each(|range| range.sub(n)),
            Ins::Csb(n, con) => {
                for mut range in ranges.drain(0..) {
                    if let Some(s) = range.nsubset(con) {
                        queue.push(s);
                    }

                    range.sub(n);

                    if let Some(s) = range.subset(con) {
                        queue.push(s);
                    }
                }
            },
            Ins::Cad(n, con) => {
                for mut range in ranges.drain(0..) {
                    if let Some(s) = range.nsubset(con) {
                        queue.push(s);
                    }

                    range.add(n);

                    if let Some(s) = range.subset(con) {
                        queue.push(s);
                    }
                }
            },
        }

        if !queue.is_empty() {
            queue.sort_by_key(|range| range.lhs);

            let mut curr = queue[0];

            for i in 1..queue.len() {
                if curr.joinable(&queue[i]) {
                    curr.join(queue[i]);
                } else {
                    ranges.push(curr);
                    curr = queue[i];
                }
            }

            if ranges.get(ranges.len().saturating_sub(1)).is_none_or(|range| curr.ne(range)) {
                ranges.push(curr);
            }

            queue.clear();
        }
    }

    ranges.into_iter().fold(0, |a, x| a + x.count())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Range {
    lhs: i64,
    rhs: i64
}

impl Range {
    fn new(from: i64, to: i64) -> Self {
        Self { lhs: from, rhs: to }
    }

    #[inline]
    fn count(&self) -> usize {
        self.rhs.abs_diff(self.lhs) as usize + 1
    }

    #[inline]
    /// reverse an add operation
    fn add(&mut self, n: i64) {
        self.lhs -= n;
        self.rhs -= n;
    }

    #[inline]
    /// reverse a sub operation
    fn sub(&mut self, n: i64) {
        (self.lhs, self.rhs) = (n - self.rhs, n - self.lhs);
    }

    #[inline]
    fn contains(&self, n: i64) -> bool {
        self.lhs <= n && n <= self.rhs
    }

    #[inline]
    /// returns a subset of self that fits the condition
    fn subset(&self, con: Con) -> Option<Range> {
        match con {
            Con::Le(m) => {
                (self.lhs <= m - 1).then_some(Range::new(self.lhs, (m - 1).min(self.rhs)))
            },
            Con::Gr(m) => {
                (m + 1 <= self.rhs).then_some(Range::new((m + 1).max(self.lhs), self.rhs))
            }
        }
    }

    #[inline]
    /// returns a subset of self that does not fit the condition
    fn nsubset(&self, con: Con) -> Option<Range> {
        match con {
            Con::Le(m) => {
                (m <= self.rhs).then_some(Range::new(m.max(self.lhs), self.rhs))
            },
            Con::Gr(m) => {
                (self.lhs <= m).then_some(Range::new(self.lhs, m.min(self.rhs)))
            }
        }
    }

    #[inline]
    fn joinable(&self, other: &Self) -> bool {
        self.contains(other.lhs) || self.contains(other.rhs) || self.contains(other.lhs - 1) || self.contains(other.rhs + 1)
    }

    #[inline]
    fn join(&mut self, other: Self) {
        self.lhs = self.lhs.min(other.lhs);
        self.rhs = self.rhs.max(other.rhs);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let expected = 26_325_365;
        let actual = part_one(Eleventh::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_two() {
        let expected = 151_371_638_198_060;
        let actual = part_two(Eleventh::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_one_examples() {
        assert_eq!(3545, part_one(Eleventh::example_input()));
    }

    #[test]
    fn test_part_two_examples() {
        assert_eq!(40, part_two(Eleventh::example_input()));
    }
}
