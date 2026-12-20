//! A small Python-like language for flight computers.
//!
//! ```text
//! # Runs once at launch.
//! target = 300
//!
//! def tick():
//!     throttle(100)
//!     if altitude() > 1:
//!         pitch(min(85, altitude() * 1.5))
//!     if apoapsis() > target:
//!         throttle(0)
//! ```
//!
//! Values are numbers, true/false, text and none. Blocks are set by
//! indentation. `def`, `return`, `if`/`elif`/`else`, `while`, `and`, `or`,
//! `not`. Assigning inside a function changes a top-level variable if one
//! has that name, otherwise it makes a local one.

use sandbox_core::rocket::Input;
use std::collections::BTreeMap;

/// The most steps one tick (or the setup) may take.
pub const STEP_BUDGET: u32 = 20_000;
/// The most variables, across all scopes.
pub const MAX_VARIABLES: usize = 256;
/// The longest script, in bytes.
pub const MAX_SOURCE: usize = 20_000;
/// The longest text value.
pub const MAX_TEXT: usize = 1_000;
const MAX_DEPTH: usize = 32;
const MAX_LOG: usize = 200;

/// What the flight computer reads each tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Readings {
    pub time_s: f64,
    pub altitude_m: f64,
    pub speed_m_s: f64,
    pub vertical_speed_m_s: f64,
    pub apoapsis_m: f64,
    pub periapsis_m: f64,
    pub thrust_n: f64,
    pub mass_kg: f64,
}

#[derive(Clone, Debug, PartialEq)]
enum Value {
    Num(f64),
    Bool(bool),
    Text(String),
    None,
}

impl Value {
    fn truthy(&self) -> bool {
        match self {
            Value::Num(n) => *n != 0.0,
            Value::Bool(b) => *b,
            Value::Text(t) => !t.is_empty(),
            Value::None => false,
        }
    }
    fn show(&self) -> String {
        match self {
            Value::Num(n) if n.fract() == 0.0 && n.abs() < 1e15 => format!("{n:.0}"),
            Value::Num(n) => format!("{n}"),
            Value::Bool(true) => "True".into(),
            Value::Bool(false) => "False".into(),
            Value::Text(t) => t.clone(),
            Value::None => "None".into(),
        }
    }
}

/// An error with the line it happened on.
#[derive(Clone, Debug, PartialEq)]
pub struct ScriptError {
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for ScriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

fn err<T>(line: usize, message: impl Into<String>) -> Result<T, ScriptError> {
    Err(ScriptError {
        line,
        message: message.into(),
    })
}

// ---- Lexing ----

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Text(String),
    Name(String),
    Op(&'static str),
    Newline,
    Indent,
    Dedent,
    End,
}

const OPS: [&str; 19] = [
    "==", "!=", "<=", ">=", "**", "+", "-", "*", "/", "%", "<", ">", "=", "(", ")", ",", ":", "[",
    "]",
];

fn lex(src: &str) -> Result<Vec<(Tok, usize)>, ScriptError> {
    if src.len() > MAX_SOURCE {
        return err(1, format!("a script is at most {MAX_SOURCE} characters"));
    }
    let mut out = Vec::new();
    let mut indents = vec![0usize];
    for (i, raw) in src.lines().enumerate() {
        let line = i + 1;
        let code = match raw.find('#') {
            Some(p) if !raw[..p].contains('"') => &raw[..p],
            _ => raw,
        };
        if code.trim().is_empty() {
            continue;
        }
        if code.starts_with('\t') {
            return err(line, "indent with spaces, not tabs");
        }
        let indent = code.len() - code.trim_start().len();
        let top = *indents.last().unwrap_or(&0);
        if indent > top {
            indents.push(indent);
            out.push((Tok::Indent, line));
        }
        while indent < *indents.last().unwrap_or(&0) {
            indents.pop();
            out.push((Tok::Dedent, line));
        }
        if indent != *indents.last().unwrap_or(&0) {
            return err(line, "this line's indent matches no block above it");
        }
        let b = code.trim_start().as_bytes();
        let mut p = 0;
        while p < b.len() {
            let c = b[p];
            if c == b' ' {
                p += 1;
            } else if c.is_ascii_digit()
                || (c == b'.' && b.get(p + 1).is_some_and(u8::is_ascii_digit))
            {
                let s = p;
                while p < b.len() && (b[p].is_ascii_digit() || b[p] == b'.' || b[p] == b'_') {
                    p += 1;
                }
                let text: String = code.trim_start()[s..p]
                    .chars()
                    .filter(|c| *c != '_')
                    .collect();
                let n = text.parse::<f64>().map_err(|_| ScriptError {
                    line,
                    message: format!("{text} is not a number"),
                })?;
                out.push((Tok::Num(n), line));
            } else if c == b'"' {
                let s = p + 1;
                p += 1;
                while p < b.len() && b[p] != b'"' {
                    p += 1;
                }
                if p >= b.len() {
                    return err(line, "this text has no closing \"");
                }
                out.push((Tok::Text(code.trim_start()[s..p].to_string()), line));
                p += 1;
            } else if c.is_ascii_alphabetic() || c == b'_' {
                let s = p;
                while p < b.len() && (b[p].is_ascii_alphanumeric() || b[p] == b'_') {
                    p += 1;
                }
                out.push((Tok::Name(code.trim_start()[s..p].to_string()), line));
            } else {
                let rest = &code.trim_start()[p..];
                let Some(op) = OPS.iter().find(|o| rest.starts_with(**o)) else {
                    return err(
                        line,
                        format!(
                            "\"{}\" is not allowed here",
                            rest.chars().next().unwrap_or(' ')
                        ),
                    );
                };
                out.push((Tok::Op(op), line));
                p += op.len();
            }
        }
        out.push((Tok::Newline, line));
    }
    let last = src.lines().count().max(1);
    while indents.len() > 1 {
        indents.pop();
        out.push((Tok::Dedent, last));
    }
    out.push((Tok::End, last));
    Ok(out)
}

// ---- Parsing ----

#[derive(Clone, Debug)]
enum Expr {
    Num(f64),
    Text(String),
    Bool(bool),
    None,
    Var(String),
    Call(String, Vec<Expr>),
    Unary(&'static str, Box<Expr>),
    Binary(&'static str, Box<Expr>, Box<Expr>),
}

#[derive(Clone, Debug)]
enum Stmt {
    Assign(String, Expr, usize),
    Expr(Expr, usize),
    If(Vec<(Expr, Vec<Stmt>)>, Vec<Stmt>, usize),
    While(Expr, Vec<Stmt>, usize),
    Def(String, Vec<String>, Vec<Stmt>, usize),
    Return(Option<Expr>, usize),
    Pass,
}

struct Parser {
    toks: Vec<(Tok, usize)>,
    at: usize,
}

const KEYWORDS: [&str; 13] = [
    "def", "return", "if", "elif", "else", "while", "and", "or", "not", "True", "False", "None",
    "pass",
];

impl Parser {
    fn peek(&self) -> &Tok {
        &self.toks[self.at.min(self.toks.len() - 1)].0
    }
    fn line(&self) -> usize {
        self.toks[self.at.min(self.toks.len() - 1)].1
    }
    fn next(&mut self) -> Tok {
        let t = self.peek().clone();
        self.at += 1;
        t
    }
    fn eat_op(&mut self, op: &str) -> bool {
        if matches!(self.peek(), Tok::Op(o) if *o == op) {
            self.at += 1;
            true
        } else {
            false
        }
    }
    fn expect_op(&mut self, op: &str) -> Result<(), ScriptError> {
        if self.eat_op(op) {
            Ok(())
        } else {
            err(self.line(), format!("expected \"{op}\""))
        }
    }
    fn is_name(&self, n: &str) -> bool {
        matches!(self.peek(), Tok::Name(x) if x == n)
    }

    fn block(&mut self) -> Result<Vec<Stmt>, ScriptError> {
        self.expect_op(":")?;
        if self.next() != Tok::Newline {
            return err(self.line(), "start the block on a new line");
        }
        if self.next() != Tok::Indent {
            return err(self.line(), "indent the lines of this block");
        }
        let mut body = Vec::new();
        while !matches!(self.peek(), Tok::Dedent | Tok::End) {
            body.push(self.stmt()?);
        }
        if *self.peek() == Tok::Dedent {
            self.at += 1;
        }
        Ok(body)
    }

    fn stmt(&mut self) -> Result<Stmt, ScriptError> {
        let line = self.line();
        let s = if self.is_name("def") {
            self.at += 1;
            let Tok::Name(name) = self.next() else {
                return err(line, "def needs a name");
            };
            self.expect_op("(")?;
            let mut params = Vec::new();
            while !self.eat_op(")") {
                let Tok::Name(p) = self.next() else {
                    return err(line, "a parameter must be a name");
                };
                params.push(p);
                if !self.eat_op(",") {
                    self.expect_op(")")?;
                    break;
                }
            }
            return Ok(Stmt::Def(name, params, self.block()?, line));
        } else if self.is_name("if") {
            self.at += 1;
            let mut arms = vec![(self.expr()?, self.block()?)];
            let mut otherwise = Vec::new();
            loop {
                if self.is_name("elif") {
                    self.at += 1;
                    arms.push((self.expr()?, self.block()?));
                } else if self.is_name("else") {
                    self.at += 1;
                    otherwise = self.block()?;
                    break;
                } else {
                    break;
                }
            }
            return Ok(Stmt::If(arms, otherwise, line));
        } else if self.is_name("while") {
            self.at += 1;
            let cond = self.expr()?;
            return Ok(Stmt::While(cond, self.block()?, line));
        } else if self.is_name("return") {
            self.at += 1;
            if *self.peek() == Tok::Newline {
                Stmt::Return(None, line)
            } else {
                Stmt::Return(Some(self.expr()?), line)
            }
        } else if self.is_name("pass") {
            self.at += 1;
            Stmt::Pass
        } else if matches!(self.peek(), Tok::Name(_))
            && matches!(self.toks.get(self.at + 1), Some((Tok::Op("="), _)))
        {
            let Tok::Name(n) = self.next() else {
                return err(line, "expected a name");
            };
            if KEYWORDS.contains(&n.as_str()) {
                return err(line, format!("{n} is a keyword"));
            }
            self.at += 1;
            Stmt::Assign(n, self.expr()?, line)
        } else {
            Stmt::Expr(self.expr()?, line)
        };
        match self.next() {
            Tok::Newline => Ok(s),
            _ => err(line, "one statement per line"),
        }
    }

    fn expr(&mut self) -> Result<Expr, ScriptError> {
        self.or()
    }
    fn or(&mut self) -> Result<Expr, ScriptError> {
        let mut l = self.and()?;
        while self.is_name("or") {
            self.at += 1;
            l = Expr::Binary("or", Box::new(l), Box::new(self.and()?));
        }
        Ok(l)
    }
    fn and(&mut self) -> Result<Expr, ScriptError> {
        let mut l = self.not()?;
        while self.is_name("and") {
            self.at += 1;
            l = Expr::Binary("and", Box::new(l), Box::new(self.not()?));
        }
        Ok(l)
    }
    fn not(&mut self) -> Result<Expr, ScriptError> {
        if self.is_name("not") {
            self.at += 1;
            return Ok(Expr::Unary("not", Box::new(self.not()?)));
        }
        self.compare()
    }
    fn compare(&mut self) -> Result<Expr, ScriptError> {
        let l = self.sum()?;
        for op in ["==", "!=", "<=", ">=", "<", ">"] {
            if self.eat_op(op) {
                return Ok(Expr::Binary(
                    op_static(op),
                    Box::new(l),
                    Box::new(self.sum()?),
                ));
            }
        }
        Ok(l)
    }
    fn sum(&mut self) -> Result<Expr, ScriptError> {
        let mut l = self.term()?;
        loop {
            let op = if self.eat_op("+") {
                "+"
            } else if self.eat_op("-") {
                "-"
            } else {
                return Ok(l);
            };
            l = Expr::Binary(op, Box::new(l), Box::new(self.term()?));
        }
    }
    fn term(&mut self) -> Result<Expr, ScriptError> {
        let mut l = self.unary()?;
        loop {
            let op = if self.eat_op("*") {
                "*"
            } else if self.eat_op("/") {
                "/"
            } else if self.eat_op("%") {
                "%"
            } else {
                return Ok(l);
            };
            l = Expr::Binary(op, Box::new(l), Box::new(self.unary()?));
        }
    }
    fn unary(&mut self) -> Result<Expr, ScriptError> {
        if self.eat_op("-") {
            return Ok(Expr::Unary("-", Box::new(self.unary()?)));
        }
        self.power()
    }
    fn power(&mut self) -> Result<Expr, ScriptError> {
        let base = self.atom()?;
        if self.eat_op("**") {
            return Ok(Expr::Binary("**", Box::new(base), Box::new(self.unary()?)));
        }
        Ok(base)
    }
    fn atom(&mut self) -> Result<Expr, ScriptError> {
        let line = self.line();
        match self.next() {
            Tok::Num(n) => Ok(Expr::Num(n)),
            Tok::Text(t) => Ok(Expr::Text(t)),
            Tok::Op("(") => {
                let e = self.expr()?;
                self.expect_op(")")?;
                Ok(e)
            }
            Tok::Name(n) if n == "True" => Ok(Expr::Bool(true)),
            Tok::Name(n) if n == "False" => Ok(Expr::Bool(false)),
            Tok::Name(n) if n == "None" => Ok(Expr::None),
            Tok::Name(n) if KEYWORDS.contains(&n.as_str()) => {
                err(line, format!("{n} cannot be used here"))
            }
            Tok::Name(n) => {
                if self.eat_op("(") {
                    let mut args = Vec::new();
                    while !self.eat_op(")") {
                        args.push(self.expr()?);
                        if !self.eat_op(",") {
                            self.expect_op(")")?;
                            break;
                        }
                    }
                    Ok(Expr::Call(n, args))
                } else {
                    Ok(Expr::Var(n))
                }
            }
            _ => err(line, "expected a value"),
        }
    }
}

fn op_static(op: &str) -> &'static str {
    ["==", "!=", "<=", ">=", "<", ">"]
        .into_iter()
        .find(|o| *o == op)
        .unwrap_or("==")
}

// ---- Running ----

enum Flow {
    Next,
    Return(Value),
}

/// A loaded script: its functions, its top-level variables and what it has
/// asked the rocket to do.
pub struct Script {
    funcs: BTreeMap<String, (Vec<String>, Vec<Stmt>)>,
    globals: BTreeMap<String, Value>,
    setup: Vec<Stmt>,
    input: Input,
    readings: Readings,
    steps: u32,
    rng: u64,
    started: bool,
    /// What the script printed, newest last.
    pub log: Vec<String>,
}

struct Frame {
    locals: BTreeMap<String, Value>,
}

impl Script {
    /// Parses a script. Nothing runs until the first [`Script::tick`].
    ///
    /// # Errors
    /// A syntax error, with its line.
    pub fn parse(src: &str, seed: u64) -> Result<Self, ScriptError> {
        let toks = lex(src)?;
        let mut p = Parser { toks, at: 0 };
        let mut setup = Vec::new();
        let mut funcs = BTreeMap::new();
        while *p.peek() != Tok::End {
            if *p.peek() == Tok::Newline {
                p.at += 1;
                continue;
            }
            match p.stmt()? {
                Stmt::Def(name, params, body, line) => {
                    if builtin(&name) {
                        return err(line, format!("{name} is already a built-in function"));
                    }
                    funcs.insert(name, (params, body));
                }
                s => setup.push(s),
            }
        }
        if !funcs.contains_key("tick") {
            return err(
                1,
                "a flight script needs a def tick(): that runs every tick",
            );
        }
        Ok(Script {
            funcs,
            globals: BTreeMap::new(),
            setup,
            input: Input::default(),
            readings: Readings::default(),
            steps: 0,
            rng: seed ^ 0x9E37_79B9_7F4A_7C15,
            started: false,
            log: Vec::new(),
        })
    }

    /// Runs the setup (on the first tick) and then `tick()`, and returns
    /// the controls. Staging lasts one tick.
    ///
    /// # Errors
    /// A run-time error, or the step budget running out, with its line.
    pub fn tick(&mut self, r: Readings) -> Result<Input, ScriptError> {
        self.readings = r;
        self.input.stage = false;
        self.steps = 0;
        if !self.started {
            self.started = true;
            let setup = std::mem::take(&mut self.setup);
            let mut top = Frame {
                locals: BTreeMap::new(),
            };
            self.run_block(&setup, &mut top, 0)?;
            self.globals.append(&mut top.locals);
            self.steps = 0;
        }
        self.call("tick", Vec::new(), 1, 0)?;
        Ok(self.input)
    }

    fn step(&mut self, line: usize) -> Result<(), ScriptError> {
        self.steps += 1;
        if self.steps > STEP_BUDGET {
            return err(
                line,
                format!(
                    "the script used more than {STEP_BUDGET} steps in one tick: is a while loop never ending?"
                ),
            );
        }
        Ok(())
    }

    fn run_block(
        &mut self,
        body: &[Stmt],
        f: &mut Frame,
        depth: usize,
    ) -> Result<Flow, ScriptError> {
        for s in body {
            if let Flow::Return(v) = self.run(s, f, depth)? {
                return Ok(Flow::Return(v));
            }
        }
        Ok(Flow::Next)
    }

    fn run(&mut self, s: &Stmt, f: &mut Frame, depth: usize) -> Result<Flow, ScriptError> {
        match s {
            Stmt::Pass => Ok(Flow::Next),
            Stmt::Assign(name, e, line) => {
                self.step(*line)?;
                let v = self.eval(e, f, *line, depth)?;
                if depth > 0 && self.globals.contains_key(name) {
                    self.globals.insert(name.clone(), v);
                } else {
                    f.locals.insert(name.clone(), v);
                }
                if self.globals.len() + f.locals.len() > MAX_VARIABLES {
                    return err(
                        *line,
                        format!("a script may have at most {MAX_VARIABLES} variables"),
                    );
                }
                Ok(Flow::Next)
            }
            Stmt::Expr(e, line) => {
                self.step(*line)?;
                self.eval(e, f, *line, depth)?;
                Ok(Flow::Next)
            }
            Stmt::If(arms, otherwise, line) => {
                for (cond, body) in arms {
                    self.step(*line)?;
                    if self.eval(cond, f, *line, depth)?.truthy() {
                        return self.run_block(body, f, depth);
                    }
                }
                self.run_block(otherwise, f, depth)
            }
            Stmt::While(cond, body, line) => loop {
                self.step(*line)?;
                if !self.eval(cond, f, *line, depth)?.truthy() {
                    return Ok(Flow::Next);
                }
                if let Flow::Return(v) = self.run_block(body, f, depth)? {
                    return Ok(Flow::Return(v));
                }
            },
            Stmt::Return(e, line) => {
                self.step(*line)?;
                let v = match e {
                    Some(e) => self.eval(e, f, *line, depth)?,
                    None => Value::None,
                };
                Ok(Flow::Return(v))
            }
            Stmt::Def(_, _, _, line) => err(*line, "define functions at the top level only"),
        }
    }

    fn call(
        &mut self,
        name: &str,
        args: Vec<Value>,
        line: usize,
        depth: usize,
    ) -> Result<Value, ScriptError> {
        if depth >= MAX_DEPTH {
            return err(line, "functions call each other too deeply");
        }
        let Some((params, body)) = self.funcs.get(name).cloned() else {
            return err(line, format!("there is no function called {name}"));
        };
        if params.len() != args.len() {
            return err(
                line,
                format!("{name} takes {} values, not {}", params.len(), args.len()),
            );
        }
        let mut f = Frame {
            locals: params.into_iter().zip(args).collect(),
        };
        match self.run_block(&body, &mut f, depth + 1)? {
            Flow::Return(v) => Ok(v),
            Flow::Next => Ok(Value::None),
        }
    }

    fn num(v: &Value, line: usize, what: &str) -> Result<f64, ScriptError> {
        match v {
            Value::Num(n) => Ok(*n),
            Value::Bool(b) => Ok(f64::from(u8::from(*b))),
            _ => err(line, format!("{what} needs a number")),
        }
    }

    #[allow(clippy::too_many_lines)]
    fn eval(
        &mut self,
        e: &Expr,
        f: &mut Frame,
        line: usize,
        depth: usize,
    ) -> Result<Value, ScriptError> {
        self.step(line)?;
        Ok(match e {
            Expr::Num(n) => Value::Num(*n),
            Expr::Text(t) => Value::Text(t.clone()),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::None => Value::None,
            Expr::Var(n) => match f.locals.get(n).or_else(|| self.globals.get(n)) {
                Some(v) => v.clone(),
                None => return err(line, format!("{n} has no value yet")),
            },
            Expr::Unary(op, x) => {
                let v = self.eval(x, f, line, depth)?;
                if *op == "not" {
                    Value::Bool(!v.truthy())
                } else {
                    Value::Num(-Self::num(&v, line, "-")?)
                }
            }
            Expr::Binary("and", a, b) => {
                let l = self.eval(a, f, line, depth)?;
                if l.truthy() {
                    self.eval(b, f, line, depth)?
                } else {
                    l
                }
            }
            Expr::Binary("or", a, b) => {
                let l = self.eval(a, f, line, depth)?;
                if l.truthy() {
                    l
                } else {
                    self.eval(b, f, line, depth)?
                }
            }
            Expr::Binary(op, a, b) => {
                let l = self.eval(a, f, line, depth)?;
                let r = self.eval(b, f, line, depth)?;
                match (op, &l, &r) {
                    (&"==", _, _) => Value::Bool(l == r),
                    (&"!=", _, _) => Value::Bool(l != r),
                    (&"+", Value::Text(x), _) => {
                        let t = format!("{x}{}", r.show());
                        if t.len() > MAX_TEXT {
                            return err(line, format!("text is at most {MAX_TEXT} characters"));
                        }
                        Value::Text(t)
                    }
                    _ => {
                        let x = Self::num(&l, line, op)?;
                        let y = Self::num(&r, line, op)?;
                        match *op {
                            "+" => Value::Num(x + y),
                            "-" => Value::Num(x - y),
                            "*" => Value::Num(x * y),
                            "/" if y == 0.0 => return err(line, "division by zero"),
                            "/" => Value::Num(x / y),
                            "%" if y == 0.0 => return err(line, "division by zero"),
                            "%" => Value::Num(x - y * (x / y).floor()),
                            "**" => Value::Num(sandbox_core::det_math::pow(x, y)),
                            "<" => Value::Bool(x < y),
                            ">" => Value::Bool(x > y),
                            "<=" => Value::Bool(x <= y),
                            ">=" => Value::Bool(x >= y),
                            _ => return err(line, format!("{op} is not an operator")),
                        }
                    }
                }
            }
            Expr::Call(name, args) => {
                let mut vals = Vec::with_capacity(args.len());
                for a in args {
                    vals.push(self.eval(a, f, line, depth)?);
                }
                if builtin(name) {
                    self.builtin(name, &vals, line)?
                } else {
                    self.call(name, vals, line, depth)?
                }
            }
        })
    }

    fn builtin(&mut self, name: &str, a: &[Value], line: usize) -> Result<Value, ScriptError> {
        let r = self.readings;
        let arg = |i: usize| -> Result<f64, ScriptError> {
            a.get(i)
                .ok_or(ScriptError {
                    line,
                    message: format!("{name} needs a value"),
                })
                .and_then(|v| Self::num(v, line, name))
        };
        Ok(match name {
            "time" => Value::Num(r.time_s),
            "altitude" => Value::Num(r.altitude_m / 1000.0),
            "speed" => Value::Num(r.speed_m_s),
            "vertical_speed" => Value::Num(r.vertical_speed_m_s),
            "apoapsis" => Value::Num(r.apoapsis_m / 1000.0),
            "periapsis" => Value::Num(r.periapsis_m / 1000.0),
            "thrust" => Value::Num(r.thrust_n / 1000.0),
            "mass" => Value::Num(r.mass_kg / 1000.0),
            "throttle" => {
                let p = arg(0)?.clamp(0.0, 100.0);
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                {
                    self.input.throttle = (p * 255.0 / 100.0).round() as u8;
                }
                Value::None
            }
            "pitch" => {
                let d = arg(0)?.clamp(-180.0, 180.0);
                #[allow(clippy::cast_possible_truncation)]
                {
                    self.input.pitch_mdeg = (d * 1000.0).round() as i32;
                }
                Value::None
            }
            "stage" => {
                self.input.stage = true;
                Value::None
            }
            "print" => {
                let t: Vec<String> = a.iter().map(Value::show).collect();
                if self.log.len() >= MAX_LOG {
                    self.log.remove(0);
                }
                self.log.push(t.join(" ").chars().take(MAX_TEXT).collect());
                Value::None
            }
            "abs" => Value::Num(arg(0)?.abs()),
            "sqrt" => Value::Num(arg(0)?.max(0.0).sqrt()),
            "floor" => Value::Num(arg(0)?.floor()),
            "round" => Value::Num(arg(0)?.round()),
            "min" => Value::Num(arg(0)?.min(arg(1)?)),
            "max" => Value::Num(arg(0)?.max(arg(1)?)),
            "clamp" => Value::Num(arg(0)?.clamp(arg(1)?.min(arg(2)?), arg(2)?.max(arg(1)?))),
            "random" => {
                // xorshift64*: the engine's own seeded generator.
                self.rng ^= self.rng >> 12;
                self.rng ^= self.rng << 25;
                self.rng ^= self.rng >> 27;
                let x = self.rng.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11;
                #[allow(clippy::cast_precision_loss)]
                Value::Num(x as f64 / (1u64 << 53) as f64)
            }
            _ => return err(line, format!("there is no function called {name}")),
        })
    }
}

/// The functions every script can call. Nothing here reads a file, the
/// network or the clock.
pub const BUILTINS: [&str; 20] = [
    "time",
    "altitude",
    "speed",
    "vertical_speed",
    "apoapsis",
    "periapsis",
    "thrust",
    "mass",
    "throttle",
    "pitch",
    "stage",
    "print",
    "abs",
    "sqrt",
    "floor",
    "round",
    "min",
    "max",
    "clamp",
    "random",
];

fn builtin(name: &str) -> bool {
    BUILTINS.contains(&name)
}

/// The example flight computer: a two-stage gravity turn to orbit.
pub const EXAMPLE: &str = "# Runs once at launch.
target = 250
staged = 0

def turn(h):
    # Lean over smoothly between 1 km and 60 km.
    return clamp((h - 1) / 59 * 80, 0, 80)

def tick():
    if apoapsis() < target:
        throttle(100)
    else:
        throttle(0)
    pitch(turn(altitude()))
    if thrust() < 1 and staged < 2 and time() > 2:
        stage()
        staged = staged + 1
        print(\"staged at\", round(altitude()), \"km\")
";

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str, r: Readings) -> Result<Script, ScriptError> {
        let mut s = Script::parse(src, 1)?;
        s.tick(r)?;
        Ok(s)
    }

    #[test]
    fn a_script_sets_the_controls() {
        let src = "def tick():\n    throttle(50)\n    pitch(altitude() * 2)\n";
        let mut s = Script::parse(src, 1).expect("parse");
        let i = s
            .tick(Readings {
                altitude_m: 10_000.0,
                ..Readings::default()
            })
            .expect("tick");
        assert_eq!(i.throttle, 128);
        assert_eq!(i.pitch_mdeg, 20_000);
    }

    #[test]
    fn globals_persist_and_functions_return() {
        let src = "n = 0\ndef twice(x):\n    return x * 2\ndef tick():\n    n = n + twice(3)\n    print(n)\n";
        let mut s = Script::parse(src, 1).expect("parse");
        for _ in 0..3 {
            s.tick(Readings::default()).expect("tick");
        }
        assert_eq!(s.log, vec!["6", "12", "18"]);
    }

    #[test]
    fn control_flow_and_logic() {
        let src = "def tick():\n    i = 0\n    total = 0\n    while i < 10:\n        if i % 2 == 0 and not i == 4:\n            total = total + i\n        elif i == 5:\n            pass\n        else:\n            total = total - 1\n        i = i + 1\n    print(total, 2 ** 3, \"ok\" + 1)\n";
        let s = run(src, Readings::default()).expect("run");
        // even except 4: 0+2+6+8 = 16; odd except 5 and the 4: 1,3,7,9 and 4 → −5.
        assert_eq!(s.log, vec!["11 8 ok1"]);
    }

    #[test]
    fn an_endless_loop_runs_out_of_steps() {
        let e = run(
            "def tick():\n    while True:\n        pass\n",
            Readings::default(),
        )
        .err()
        .expect("budget");
        assert!(e.message.contains("steps"), "{e}");
        assert_eq!(e.line, 2);
    }

    #[test]
    fn runaway_recursion_and_variables_are_capped() {
        let e = run(
            "def f(x):\n    return f(x)\ndef tick():\n    f(1)\n",
            Readings::default(),
        )
        .err()
        .expect("depth");
        assert!(e.message.contains("deeply"), "{e}");
    }

    #[test]
    fn there_is_no_way_to_reach_files_or_the_network() {
        for name in [
            "open",
            "read",
            "write",
            "exec",
            "eval",
            "import",
            "socket",
            "__import__",
        ] {
            let src = format!("def tick():\n    {name}(\"x\")\n");
            let e = run(&src, Readings::default()).err().expect("refused");
            assert!(e.message.contains("no function"), "{name}: {e}");
        }
        assert!(Script::parse("import os\ndef tick():\n    pass\n", 1).is_err());
    }

    #[test]
    fn errors_name_the_line() {
        let e = Script::parse("def tick():\n    x = (1 +\n", 1)
            .err()
            .expect("syntax");
        assert_eq!(e.line, 2);
        assert!(Script::parse("x = 1\n", 1).is_err(), "needs tick");
        let e = run("def tick():\n    print(y)\n", Readings::default())
            .err()
            .expect("y");
        assert_eq!(e.to_string(), "line 2: y has no value yet");
    }

    #[test]
    fn the_same_seed_gives_the_same_random_numbers() {
        let src = "def tick():\n    print(round(random() * 1000))\n";
        let a = run(src, Readings::default()).expect("a").log;
        let b = run(src, Readings::default()).expect("b").log;
        assert_eq!(a, b);
    }

    #[test]
    fn the_example_parses_and_runs() {
        let mut s = Script::parse(EXAMPLE, 1).expect("parse");
        let i = s.tick(Readings::default()).expect("tick");
        assert_eq!(i.throttle, 255);
    }
}
