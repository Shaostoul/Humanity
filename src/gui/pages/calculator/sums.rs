//! The Calculator's sums: what each key does to the sum on the display, and the answer (2026-12-22,
//! BUG-655). Until then the page worked strictly from the left, so 2 + 3 * 4 gave 20, and any bracket
//! gave an error.
//!
//! The order is the one people are taught: brackets, then powers (from the right: 2^3^2 is 2^9), then
//! times and divide, then plus and minus, each of those from the left; -2^2 is -4. Also: % after a
//! value is a hundredth of it, a value written against a bracket or a name means times (2pi, 3(4+1)),
//! sin cos tan take degrees, log ln sqrt fact, and the numbers pi and e.
//!
//! THE WEBSITE'S TWIN IS web/shared/sums.js, and both must give every answer in
//! tests/fixtures/calculator_sums.txt. Std only, no words and no drawing, so its tests also run by
//! themselves in a second: `rustc --test src/gui/pages/calculator/sums.rs`.

/// What a sum can be told to do no more than this long: past it a key types nothing. It also bounds
/// how deep the brackets go.
const LONGEST: usize = 200;
/// How many past sums are kept.
const KEPT: usize = 20;
/// Digits of an answer as shown, and as it goes on into the next sum (1/3 * 3 is 1).
const SHOWN: usize = 12;
const CARRIED: usize = 15;

/// Why there is no answer. The page has the words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// It cannot be read, or has no answer a number can give (the square root of -1, 10^400).
    Unreadable,
    DivideByZero,
}

/// A sum worked out, in the history.
#[derive(Debug, Clone, PartialEq)]
pub struct Past {
    pub sum: String,
    pub answer: f64,
}

/// The pad: the sum being typed, its answer once = is pressed, and the past ones, newest first.
#[derive(Debug, Clone, Default)]
pub struct Pad {
    sum: String,
    answer: Option<Result<f64, Fault>>,
    pub history: Vec<Past>,
}

impl Pad {
    /// One key: "C", "DEL", "=", or what the key types ("7", "+", "sin(", "^2", "pi").
    pub fn press(&mut self, key: &str) {
        match key {
            "C" => (self.sum, self.answer) = (String::new(), None),
            // After = the last thing typed was the =, so the sum comes back to be changed.
            "DEL" => {
                if self.answer.take().is_none() {
                    let last = ["sin(", "cos(", "tan(", "log(", "ln(", "sqrt(", "fact(", "pi"].iter().find(|w| self.sum.ends_with(**w));
                    self.sum.truncate(self.sum.len().saturating_sub(last.map_or(1, |w| w.len())));
                }
            }
            "=" => self.work_out(),
            _ => self.type_in(key),
        }
    }

    fn work_out(&mut self) {
        if self.answer.is_some() || self.sum.is_empty() {
            return;
        }
        let count = |c: char| self.sum.matches(c).count();
        let open = count('(').saturating_sub(count(')'));
        self.sum.push_str(&")".repeat(open));
        let answer = work_out(&self.sum);
        if let Ok(answer) = answer {
            self.history.insert(0, Past { sum: self.sum.clone(), answer });
            self.history.truncate(KEPT);
        }
        self.answer = Some(answer);
    }

    fn type_in(&mut self, key: &str) {
        let goes_on = key.starts_with(['+', '-', '*', '/', '^', '%']);
        match self.answer.take() {
            Some(Ok(v)) if goes_on => {
                self.sum = write(v, CARRIED);
                // -3 squared is 9, but -3^2 is -9.
                if key.starts_with(['^', '%']) && !self.sum.chars().all(|c| c.is_ascii_digit() || c == '.') {
                    self.sum = format!("({})", self.sum);
                }
            }
            Some(_) => self.sum.clear(),
            None => {}
        }
        if self.sum.is_empty() && goes_on && key != "-" {
            self.sum.push('0');
        }
        if self.sum.len() + key.len() <= LONGEST {
            self.sum.push_str(key);
        }
    }

    /// Puts a past sum and its answer back, as they stood when it was worked out.
    pub fn put_back(&mut self, which: usize) {
        if let Some(past) = self.history.get(which) {
            (self.sum, self.answer) = (past.sum.clone(), Some(Ok(past.answer)));
        }
    }

    /// The small line: the sum, once it has its answer under it.
    pub fn small(&self) -> String {
        if self.answer.is_some() { format!("{} =", self.sum) } else { String::new() }
    }

    /// The big line: the sum being typed, or its answer.
    pub fn big(&self) -> Result<String, Fault> {
        match self.answer {
            Some(answer) => answer.map(shown),
            None if self.sum.is_empty() => Ok("0".into()),
            None => Ok(self.sum.clone()),
        }
    }
}

/// An answer as it is shown.
pub fn shown(v: f64) -> String {
    write(v, SHOWN)
}

/// A number in so many digits, as the pad could type it: whole numbers whole, very large and very
/// small ones as 1.5*10^21.
fn write(v: f64, digits: usize) -> String {
    if v == 0.0 {
        return "0".into();
    }
    if v.fract() == 0.0 && v.abs() < 1e15 {
        return format!("{v}");
    }
    // The nudge rounds a half up, as the website's does.
    let text = format!("{:.*e}", digits - 1, v * (1.0 + f64::EPSILON));
    let (front, power) = text.split_once('e').unwrap_or((&text, "0"));
    let power: i32 = power.parse().unwrap_or(0);
    let number = |s: &str| s.parse::<f64>().unwrap_or(v);
    if (-6..15).contains(&power) { format!("{}", number(&text)) } else { format!("{}*10^{power}", number(front)) }
}

/// The answer to a sum as typed.
pub fn work_out(sum: &str) -> Result<f64, Fault> {
    let mut r = Reader { text: sum.as_bytes(), at: 0 };
    let v = r.sum()?;
    if r.at == r.text.len() { Ok(v) } else { Err(Fault::Unreadable) }
}

/// A number the computer can hold, or a fault: never infinity, never "not a number".
fn held(v: f64) -> Result<f64, Fault> {
    if v.is_finite() { Ok(v) } else { Err(Fault::Unreadable) }
}

/// Plus: what is left when two numbers cancel but for the computer's own rounding is nothing
/// (0.1 + 0.2 - 0.3 is 0, not 0.00000000000000005).
fn plus(a: f64, b: f64) -> Result<f64, Fault> {
    let v = held(a + b)?;
    Ok(if v.abs() <= 5e-16 * a.abs().max(b.abs()) { 0.0 } else { v })
}

/// Sine and cosine of an angle in degrees, exact at each quarter turn (sin 180 is 0).
fn sine_cosine(degrees: f64) -> (f64, f64) {
    let turn = degrees % 360.0;
    let turn = if turn < 0.0 { turn + 360.0 } else { turn };
    if turn % 90.0 == 0.0 {
        return [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)][(turn / 90.0) as usize % 4];
    }
    turn.to_radians().sin_cos()
}

fn factorial(n: f64) -> Result<f64, Fault> {
    if n < 0.0 || n.fract() != 0.0 || n > 170.0 {
        return Err(Fault::Unreadable);
    }
    Ok((2..=n as u32).map(f64::from).product())
}

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn next(&self) -> u8 {
        self.text.get(self.at).copied().unwrap_or(0)
    }

    fn take(&mut self, c: u8) -> bool {
        let here = self.next() == c;
        self.at += usize::from(here);
        here
    }

    /// sum := term (('+' | '-') term)*
    fn sum(&mut self) -> Result<f64, Fault> {
        let mut v = self.term()?;
        loop {
            if self.take(b'+') {
                v = plus(v, self.term()?)?;
            } else if self.take(b'-') {
                v = plus(v, -self.term()?)?;
            } else {
                return Ok(v);
            }
        }
    }

    /// term := signed (('*' | '/') signed | signed written straight after)*
    fn term(&mut self) -> Result<f64, Fault> {
        let mut v = self.signed()?;
        loop {
            if self.take(b'*') {
                v = held(v * self.signed()?)?;
            } else if self.take(b'/') {
                let by = self.signed()?;
                if by == 0.0 {
                    return Err(Fault::DivideByZero);
                }
                v = held(v / by)?;
            } else if self.next() == b'(' || self.next().is_ascii_alphabetic() {
                v = held(v * self.signed()?)?;
            } else if (self.next().is_ascii_digit() || self.next() == b'.') && self.text[self.at - 1] == b')' {
                // A number straight after a bracket is times; after anything else (1.2.3) it is a slip.
                v = held(v * self.signed()?)?;
            } else {
                return Ok(v);
            }
        }
    }

    /// signed := ('-' | '+') signed | power
    fn signed(&mut self) -> Result<f64, Fault> {
        if self.take(b'-') {
            return Ok(-self.signed()?);
        }
        if self.take(b'+') {
            return self.signed();
        }
        self.power()
    }

    /// power := value '%'* ('^' signed)?
    fn power(&mut self) -> Result<f64, Fault> {
        let mut v = self.value()?;
        while self.take(b'%') {
            v /= 100.0;
        }
        if self.take(b'^') {
            v = held(v.powf(self.signed()?))?;
        }
        Ok(v)
    }

    /// value := number | '(' sum ')' | a function '(' sum ')' | 'pi' | 'e'
    fn value(&mut self) -> Result<f64, Fault> {
        if self.next() == b'(' {
            return self.bracket();
        }
        if self.next().is_ascii_alphabetic() {
            return self.name();
        }
        let from = self.at;
        while self.next().is_ascii_digit() {
            self.at += 1;
        }
        if self.take(b'.') {
            while self.next().is_ascii_digit() {
                self.at += 1;
            }
        }
        std::str::from_utf8(&self.text[from..self.at]).ok().and_then(|n| n.parse().ok()).ok_or(Fault::Unreadable)
    }

    fn bracket(&mut self) -> Result<f64, Fault> {
        if !self.take(b'(') {
            return Err(Fault::Unreadable);
        }
        let v = self.sum()?;
        if self.take(b')') { Ok(v) } else { Err(Fault::Unreadable) }
    }

    fn name(&mut self) -> Result<f64, Fault> {
        let rest = &self.text[self.at..];
        let Some(name) = ["sin", "cos", "tan", "log", "ln", "sqrt", "fact", "pi", "e"].into_iter().find(|n| rest.starts_with(n.as_bytes())) else {
            return Err(Fault::Unreadable);
        };
        self.at += name.len();
        match name {
            "pi" => return Ok(std::f64::consts::PI),
            "e" => return Ok(std::f64::consts::E),
            _ => {}
        }
        let v = self.bracket()?;
        match name {
            "sin" => Ok(sine_cosine(v).0),
            "cos" => Ok(sine_cosine(v).1),
            "tan" => {
                let (s, c) = sine_cosine(v);
                held(s / c)
            }
            "log" => held(v.log10()),
            "ln" => held(v.ln()),
            "sqrt" => held(v.sqrt()),
            _ => factorial(v),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lines of tests/fixtures/calculator_sums.txt, their fields apart.
    fn lines() -> Vec<Vec<String>> {
        let text = std::fs::read_to_string("tests/fixtures/calculator_sums.txt").expect("the shared sums");
        text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split('|').map(|f| f.trim().to_string()).collect()).collect()
    }

    fn said(answer: Result<String, Fault>) -> String {
        answer.unwrap_or_else(|f| if f == Fault::DivideByZero { "ZERO".into() } else { "ERROR".into() })
    }

    /// THE APP AND THE WEBSITE GIVE THE SAME ANSWER TO THE SAME SUM, in the order people are taught.
    /// Seen red 2026-12-22 on the page as it was, which worked from the left: "2+3*4: 20, not 14".
    #[test]
    fn every_shared_sum_has_its_answer() {
        let mut wrong = Vec::new();
        for f in lines().iter().filter(|f| f[0] != "keys") {
            let want = match f[0].as_str() {
                "sum" => f[2].as_str(),
                "zero" => "ZERO",
                _ => "ERROR",
            };
            let got = said(work_out(&f[1]).map(shown));
            if got != want {
                wrong.push(format!("{}: {got}, not {want}", f[1]));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert!(lines().len() > 100, "the whole file is read");
    }

    /// What the keys do, press by press: DEL, an open bracket, going on from an answer.
    #[test]
    fn every_shared_run_of_keys_ends_as_it_says() {
        let mut wrong = Vec::new();
        for f in lines().iter().filter(|f| f[0] == "keys") {
            let mut pad = Pad::default();
            f[1].split_whitespace().for_each(|k| pad.press(k));
            let got = (pad.small(), said(pad.big()));
            if got != (f[2].clone(), f[3].clone()) {
                wrong.push(format!("{}: {got:?}, not {:?}", f[1], (&f[2], &f[3])));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The history: newest first, twenty at most, no sum that failed, and a line of it goes back whole.
    #[test]
    fn the_history_keeps_twenty_and_puts_one_back() {
        let mut pad = Pad::default();
        for n in 1..=23 {
            n.to_string().chars().for_each(|c| pad.press(&c.to_string()));
            ["*", "2", "=", "C"].iter().for_each(|k| pad.press(k));
        }
        ["2", "+", "="].iter().for_each(|k| pad.press(k));
        assert_eq!((pad.history.len(), pad.history[0].sum.as_str(), pad.history[19].sum.as_str()), (20, "23*2", "4*2"));
        pad.put_back(19);
        assert_eq!((pad.small(), pad.big()), ("4*2 =".into(), Ok("8".into())));
        pad.press("+");
        assert_eq!(pad.big(), Ok("8+".into()));
    }

    /// A key held down does not grow the sum without end, and the deepest it can be is read.
    #[test]
    fn a_sum_has_a_length() {
        let mut pad = Pad::default();
        (0..5000).for_each(|_| pad.press("("));
        assert_eq!(pad.big().map(|s| s.len()), Ok(LONGEST));
        pad.press("=");
        assert_eq!(pad.big(), Err(Fault::Unreadable));
    }
}
