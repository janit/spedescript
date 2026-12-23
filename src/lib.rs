#[cfg(target_arch = "wasm32")]
mod wasm;

use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::fmt;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, BufRead, Write};
use std::rc::Rc;

pub const VOE_RAHMA: &str = "Voe rähmä";
pub const KYMPPITONNI: i64 = 10_000;
pub const INCLUDE: &str = "#include \"spedescriptlib.hpp\"";

const MAX_NESTING: usize = 200;

#[derive(Debug, Clone, PartialEq)]
pub struct SyntaxError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rivi {}: {}", self.line, self.message)
    }
}

impl std::error::Error for SyntaxError {}

#[derive(Debug)]
pub enum RunError {
    StepLimit,
    Io(io::Error),
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunError::StepLimit => write!(f, "ohjelma ei ota loppuakseen, askeleet loppu kesken"),
            RunError::Io(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for RunError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Suottaapi,
    Suattaapi,
}

impl Type {
    fn noun(self) -> &'static str {
        match self {
            Type::Suottaapi => "luku",
            Type::Suattaapi => "teksti",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub declarations: Vec<Declaration>,
    pub main: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Declaration {
    pub name: String,
    pub kind: Type,
    pub value: Expression,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Helvata(Expression),
    Tokasta(Expression),
    AntaaOlla,
    VoeRahma,
    HapyEndko,
    MenettaaMuistinsa,
    MuistiPalaileePatkittain,
    OllaVuan {
        variable: usize,
        value: Expression,
    },
    Muistaakseni {
        cell: Expression,
        value: Expression,
    },
    Nimittain {
        subject: Expression,
        arms: Vec<Arm>,
    },
    AinaVuan {
        condition: Expression,
        body: Vec<Statement>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Arm {
    pub label: Label,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label {
    SuattaapiOllaEtta(i64),
    VuanSuattaapiOlla,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Number(i64),
    Text(Rc<str>),
    Variable(usize),
    Muistaakseni(Box<Expression>),
    Kuulemma,
    Call(Function, Vec<Expression>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Function {
    Ynnee,
    Vahentee,
    Kertoo,
    Jakkaa,
    Jiannos,
    SamaSe,
    Vahemman,
    EiOo,
    Seka,
    Tahi,
    Pituus,
    Pala,
    Koodi,
    Merkki,
    Luvuksi,
    Lottovoittaja,
    TuplaUuno,
}

impl Function {
    fn named(word: &str) -> Option<Function> {
        Some(match word {
            "ynnee" => Function::Ynnee,
            "vahentee" => Function::Vahentee,
            "kertoo" => Function::Kertoo,
            "jakkaa" => Function::Jakkaa,
            "jiannos" => Function::Jiannos,
            "sama_se" => Function::SamaSe,
            "vahemman" => Function::Vahemman,
            "ei_oo" => Function::EiOo,
            "seka" => Function::Seka,
            "tahi" => Function::Tahi,
            "pituus" => Function::Pituus,
            "pala" => Function::Pala,
            "koodi" => Function::Koodi,
            "merkki" => Function::Merkki,
            "luvuksi" => Function::Luvuksi,
            "lottovoittaja" => Function::Lottovoittaja,
            "tupla_uuno" => Function::TuplaUuno,
            _ => return None,
        })
    }

    fn result(self, arguments: &[Type]) -> Option<Type> {
        use Type::{Suattaapi as T, Suottaapi as N};
        match (self, arguments) {
            (Function::Ynnee, [N, N]) => Some(N),
            (Function::Ynnee, [_, _]) => Some(T),
            (
                Function::Vahentee
                | Function::Kertoo
                | Function::Jakkaa
                | Function::Jiannos
                | Function::Seka
                | Function::Tahi,
                [N, N],
            ) => Some(N),
            (Function::SamaSe | Function::Vahemman, [a, b]) if a == b => Some(N),
            (Function::EiOo | Function::Lottovoittaja | Function::TuplaUuno, [N]) => Some(N),
            (Function::TuplaUuno, [T]) => Some(T),
            (Function::Pituus | Function::Koodi | Function::Luvuksi, [T]) => Some(N),
            (Function::Pala, [T, N, N]) => Some(T),
            (Function::Merkki, [N]) => Some(T),
            _ => None,
        }
    }
}

const KEYWORDS: &[&str] = &[
    "suattaapi",
    "suottaapi",
    "olla",
    "olla_vuan",
    "nimittain",
    "suattaapi_olla_etta",
    "vuan_suattaapi_olla",
    "aina_vuan",
    "eheheh",
    "helvata",
    "tokasta",
    "antaa_olla",
    "voe_rahma",
    "muistaakseni",
    "kuulemma",
    "kymppitonni",
    "hapy_endko",
    "menettaa_muistinsa",
    "muisti_palailee_patkittain",
];

const CPP_WORDS: &[&str] = &[
    "alignas",
    "alignof",
    "and",
    "and_eq",
    "asm",
    "auto",
    "bitand",
    "bitor",
    "bool",
    "break",
    "case",
    "catch",
    "char",
    "char8_t",
    "char16_t",
    "char32_t",
    "class",
    "compl",
    "concept",
    "const",
    "consteval",
    "constexpr",
    "constinit",
    "const_cast",
    "continue",
    "co_await",
    "co_return",
    "co_yield",
    "decltype",
    "default",
    "delete",
    "do",
    "double",
    "dynamic_cast",
    "else",
    "enum",
    "explicit",
    "export",
    "extern",
    "false",
    "float",
    "for",
    "friend",
    "goto",
    "if",
    "inline",
    "int",
    "long",
    "mutable",
    "namespace",
    "new",
    "noexcept",
    "not",
    "not_eq",
    "nullptr",
    "operator",
    "or",
    "or_eq",
    "private",
    "protected",
    "public",
    "register",
    "reinterpret_cast",
    "requires",
    "return",
    "short",
    "signed",
    "sizeof",
    "static",
    "static_assert",
    "static_cast",
    "struct",
    "switch",
    "template",
    "this",
    "thread_local",
    "throw",
    "true",
    "try",
    "typedef",
    "typeid",
    "typename",
    "union",
    "unsigned",
    "using",
    "virtual",
    "void",
    "volatile",
    "wchar_t",
    "while",
    "xor",
    "xor_eq",
    "main",
    "std",
    "spede",
    "NULL",
    "EOF",
    "stdin",
    "stdout",
    "stderr",
    "errno",
];

fn name_problem(word: &str) -> Option<&'static str> {
    if KEYWORDS.contains(&word) || Function::named(word).is_some() {
        return Some("on SpedeScriptin oma sana");
    }
    if CPP_WORDS.contains(&word) {
        return Some("on kääntäjän oma sana");
    }
    if word.starts_with('_') || word.contains("__") || word.starts_with("spede_") {
        return Some("on kääntäjälle varattu nimi");
    }
    None
}

fn error(line: usize, message: impl Into<String>) -> SyntaxError {
    SyntaxError {
        line,
        message: message.into(),
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Word(String),
    Int(i64),
    Text(Rc<str>),
    Open,
    Close,
    Comma,
}

impl Token {
    fn describe(&self) -> String {
        match self {
            Token::Word(word) => word.clone(),
            Token::Int(n) => n.to_string(),
            Token::Text(_) => "merkkijono".to_string(),
            Token::Open => "(".to_string(),
            Token::Close => ")".to_string(),
            Token::Comma => ",".to_string(),
        }
    }
}

fn tokenize(source: &str) -> Result<Vec<(Token, usize)>, SyntaxError> {
    let mut tokens = Vec::new();
    let mut included = false;
    for (index, raw_line) in source.lines().enumerate() {
        let line = index + 1;
        let trimmed = raw_line.trim();
        if trimmed.starts_with('#') {
            if trimmed != INCLUDE {
                return Err(error(
                    line,
                    format!("ainoo rivi, joka suap alakaa #-merkillä, on {INCLUDE}"),
                ));
            }
            if included {
                return Err(error(line, format!("{INCLUDE} on jo kertaalleen sanottu")));
            }
            if !tokens.is_empty() {
                return Err(error(
                    line,
                    format!("{INCLUDE} pittää olla ennen ku mittään muuta sanotaan"),
                ));
            }
            included = true;
            continue;
        }
        let chars: Vec<char> = raw_line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c == ' ' || c == '\t' || c == '\r' {
                i += 1;
            } else if c == '/' && chars.get(i + 1) == Some(&'/') {
                break;
            } else if !included {
                return Err(error(
                    line,
                    format!("ohjelman pittää alakaa rivillä {INCLUDE}"),
                ));
            } else if c == '(' {
                tokens.push((Token::Open, line));
                i += 1;
            } else if c == ')' {
                tokens.push((Token::Close, line));
                i += 1;
            } else if c == ',' {
                tokens.push((Token::Comma, line));
                i += 1;
            } else if c == '"' {
                let (text, next) = string_literal(&chars, i + 1, line)?;
                tokens.push((Token::Text(text.into()), line));
                i = next;
            } else if c.is_ascii_digit()
                || (c == '-' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
            {
                let start = i;
                i += 1;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
                if chars
                    .get(i)
                    .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.')
                {
                    return Err(error(line, "luvun perässä roikkuu jottain ylimiärästä"));
                }
                let digits: String = chars[start..i].iter().collect();
                let unsigned = digits.trim_start_matches('-');
                if unsigned.len() > 1 && unsigned.starts_with('0') {
                    return Err(error(
                        line,
                        "etunollat jätetään pois, muuten kääntäjä luuloo lukuva oktaaliks",
                    ));
                }
                let value = digits
                    .parse::<i64>()
                    .ok()
                    .filter(|n| *n != i64::MIN)
                    .ok_or_else(|| error(line, "luku on liijan iso"))?;
                tokens.push((Token::Int(value), line));
            } else if c.is_ascii_alphabetic() || c == '_' {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                tokens.push((Token::Word(chars[start..i].iter().collect()), line));
            } else {
                return Err(error(line, format!("outo merkki {c}")));
            }
        }
    }
    if !included {
        return Err(error(
            1,
            format!("ohjelman pittää alakaa rivillä {INCLUDE}"),
        ));
    }
    Ok(tokens)
}

fn string_literal(
    chars: &[char],
    mut i: usize,
    line: usize,
) -> Result<(String, usize), SyntaxError> {
    let mut text = String::new();
    while i < chars.len() {
        match chars[i] {
            '"' => return Ok((text, i + 1)),
            '\\' => {
                let escaped = match chars.get(i + 1) {
                    Some('n') => '\n',
                    Some('t') => '\t',
                    Some('"') => '"',
                    Some('\\') => '\\',
                    _ => {
                        return Err(error(
                            line,
                            "merkkijonossa kelepoo vuan \\n, \\t, \\\" ja \\\\",
                        ))
                    }
                };
                text.push(escaped);
                i += 2;
            }
            '?' if chars.get(i + 1) == Some(&'?') => {
                return Err(error(
                    line,
                    "kahta kysymysmerkkiä peräkkäin ei passoo kysyä, kääntäjä hermostuu",
                ));
            }
            c => {
                text.push(c);
                i += 1;
            }
        }
    }
    Err(error(line, "merkkijono jiäpi aaki"))
}

pub fn parse(source: &str) -> Result<Program, SyntaxError> {
    let tokens = tokenize(source)?;
    let mut parser = Parser {
        tokens,
        pos: 0,
        declarations: Vec::new(),
    };
    let main = parser.program()?;
    Ok(Program {
        declarations: parser.declarations,
        main,
    })
}

struct Parser {
    tokens: Vec<(Token, usize)>,
    pos: usize,
    declarations: Vec<Declaration>,
}

impl Parser {
    fn program(&mut self) -> Result<Vec<Statement>, SyntaxError> {
        loop {
            if self.pos >= self.tokens.len() {
                return Err(self.error_here("ohjelmasta puuttuu suottaapi olla"));
            }
            if self.at_word("suottaapi") && self.word_at(self.pos + 1) == Some("olla") {
                self.pos += 2;
                let main = self.statements(0, false)?;
                self.expect_word("eheheh")?;
                if self.pos != self.tokens.len() {
                    return Err(self
                        .error_here("viimesen eheheh:n jäläkeen ei oo ennee mittään sanottavvoo"));
                }
                return Ok(main);
            }
            self.declaration()?;
        }
    }

    fn declaration(&mut self) -> Result<(), SyntaxError> {
        let line = self.line();
        let kind = if self.at_word("suottaapi") {
            Type::Suottaapi
        } else if self.at_word("suattaapi") {
            Type::Suattaapi
        } else {
            return Err(self.error_here("tässä pitäs olla suottaapi tahi suattaapi"));
        };
        self.pos += 1;
        let name = match self.next_token()? {
            Token::Word(name) => name,
            other => {
                return Err(error(
                    line,
                    format!("muuttujan nimeks ei kelepoo {}", other.describe()),
                ))
            }
        };
        if let Some(problem) = name_problem(&name) {
            return Err(error(line, format!("{name} {problem}, keksi muu nimi")));
        }
        if self.declarations.iter().any(|d| d.name == name) {
            return Err(error(line, format!("{name} on jo olemassa")));
        }
        self.expect_word("olla_vuan")?;
        self.expect(Token::Open)?;
        let (value, found) = self.expression(0)?;
        self.expect(Token::Close)?;
        if found != kind {
            return Err(error(
                line,
                format!(
                    "{name} suattaapi olla {}, vuan sille tarjotaan {}",
                    kind.noun(),
                    partitive(found)
                ),
            ));
        }
        self.declarations.push(Declaration {
            name,
            kind,
            value,
            line,
        });
        Ok(())
    }

    fn statements(&mut self, depth: usize, breakable: bool) -> Result<Vec<Statement>, SyntaxError> {
        if depth > MAX_NESTING {
            return Err(self.error_here("liijan monta lohkoo sisäkkäin"));
        }
        let mut statements = Vec::new();
        loop {
            if self.pos >= self.tokens.len() {
                return Err(self.error_here("lohko jiäpi aaki, eheheh puuttuu"));
            }
            if self.at_word("eheheh")
                || self.at_word("suattaapi_olla_etta")
                || self.at_word("vuan_suattaapi_olla")
            {
                return Ok(statements);
            }
            statements.push(self.statement(depth, breakable)?);
        }
    }

    fn statement(&mut self, depth: usize, breakable: bool) -> Result<Statement, SyntaxError> {
        let line = self.line();
        let word = match self.next_token()? {
            Token::Word(word) => word,
            other => {
                return Err(error(
                    line,
                    format!("tässä pitäs olla käsky eikä {}", other.describe()),
                ))
            }
        };
        match word.as_str() {
            "helvata" | "tokasta" => {
                if word == "helvata" && !breakable {
                    return Err(error(
                        line,
                        "helvata on samalla break, joten se tarvihtee ympärilleen nimittain- tahi aina_vuan-lohkon",
                    ));
                }
                self.expect(Token::Open)?;
                let (value, _) = self.expression(0)?;
                self.expect(Token::Close)?;
                Ok(if word == "helvata" {
                    Statement::Helvata(value)
                } else {
                    Statement::Tokasta(value)
                })
            }
            "antaa_olla" => {
                if !breakable {
                    return Err(error(
                        line,
                        "antaa_olla tarvihtee ympärilleen nimittain- tahi aina_vuan-lohkon",
                    ));
                }
                Ok(Statement::AntaaOlla)
            }
            "voe_rahma" => Ok(Statement::VoeRahma),
            "hapy_endko" => Ok(Statement::HapyEndko),
            "menettaa_muistinsa" => Ok(Statement::MenettaaMuistinsa),
            "muisti_palailee_patkittain" => Ok(Statement::MuistiPalaileePatkittain),
            "nimittain" => self.nimittain(depth + 1, line),
            "aina_vuan" => {
                self.expect(Token::Open)?;
                let condition = self.number(line, "aina_vuan")?;
                self.expect(Token::Close)?;
                let body = self.statements(depth + 1, true)?;
                if !self.at_word("eheheh") {
                    return Err(self.error_here("aina_vuan-lohko loppuu sanaan eheheh"));
                }
                self.pos += 1;
                Ok(Statement::AinaVuan { condition, body })
            }
            "muistaakseni" => {
                self.expect(Token::Open)?;
                let cell = self.number(line, "muistaakseni")?;
                self.expect(Token::Close)?;
                self.expect_word("olla_vuan")?;
                self.expect(Token::Open)?;
                let value = self.number(line, "muistaakseni")?;
                self.expect(Token::Close)?;
                Ok(Statement::Muistaakseni { cell, value })
            }
            "suottaapi" | "suattaapi" => Err(error(
                line,
                "muuttujat esitellään ennen ku sanotaan suottaapi olla",
            )),
            name => {
                let Some(variable) = self.declarations.iter().position(|d| d.name == name) else {
                    return Err(error(line, format!("{name} ei oo käsky eikä muuttujakaan")));
                };
                let kind = self.declarations[variable].kind;
                self.expect_word("olla_vuan")?;
                self.expect(Token::Open)?;
                let (value, found) = self.expression(0)?;
                self.expect(Token::Close)?;
                if found != kind {
                    return Err(error(
                        line,
                        format!(
                            "{name} suattaapi olla {}, vuan sille tarjotaan {}",
                            kind.noun(),
                            partitive(found)
                        ),
                    ));
                }
                Ok(Statement::OllaVuan { variable, value })
            }
        }
    }

    fn nimittain(&mut self, depth: usize, line: usize) -> Result<Statement, SyntaxError> {
        self.expect(Token::Open)?;
        let subject = self.number(line, "nimittain")?;
        self.expect(Token::Close)?;
        let mut arms: Vec<Arm> = Vec::new();
        loop {
            let label_line = self.line();
            let label = if self.at_word("eheheh") {
                self.pos += 1;
                return Ok(Statement::Nimittain { subject, arms });
            } else if self.at_word("suattaapi_olla_etta") {
                self.pos += 1;
                self.expect(Token::Open)?;
                let value = match self.next_token()? {
                    Token::Int(n) => n,
                    _ => {
                        return Err(error(
                            label_line,
                            "suattaapi_olla_etta tarvihtee ihan oikeen luvun",
                        ))
                    }
                };
                self.expect(Token::Close)?;
                Label::SuattaapiOllaEtta(value)
            } else if self.at_word("vuan_suattaapi_olla") {
                self.pos += 1;
                Label::VuanSuattaapiOlla
            } else {
                return Err(self.error_here(
                    "nimittain-lohkossa pittää ensin sannoo suattaapi_olla_etta tahi vuan_suattaapi_olla",
                ));
            };
            if arms.iter().any(|a| a.label == label) {
                return Err(error(
                    label_line,
                    "tuo vaehtoehto on jo kertaalleen käsitelty",
                ));
            }
            let body = self.statements(depth, true)?;
            arms.push(Arm { label, body });
        }
    }

    fn number(&mut self, line: usize, wanted_by: &str) -> Result<Expression, SyntaxError> {
        let (value, kind) = self.expression(0)?;
        if kind != Type::Suottaapi {
            return Err(error(
                line,
                format!("{wanted_by} tarvihtee luvun eikä tekstiä"),
            ));
        }
        Ok(value)
    }

    fn expression(&mut self, depth: usize) -> Result<(Expression, Type), SyntaxError> {
        if depth > MAX_NESTING {
            return Err(self.error_here("liijan monta sulukua sisäkkäin"));
        }
        let line = self.line();
        let word = match self.next_token()? {
            Token::Int(n) => return Ok((Expression::Number(n), Type::Suottaapi)),
            Token::Text(t) => return Ok((Expression::Text(t), Type::Suattaapi)),
            Token::Word(word) => word,
            other => {
                return Err(error(
                    line,
                    format!("tässä pitäs olla arvo eikä {}", other.describe()),
                ))
            }
        };
        if word == "kymppitonni" {
            return Ok((Expression::Number(KYMPPITONNI), Type::Suottaapi));
        }
        if word == "kuulemma" {
            return Ok((Expression::Kuulemma, Type::Suattaapi));
        }
        if word == "muistaakseni" {
            self.expect(Token::Open)?;
            let cell = self.number(line, "muistaakseni")?;
            self.expect(Token::Close)?;
            return Ok((Expression::Muistaakseni(Box::new(cell)), Type::Suottaapi));
        }
        if let Some(function) = Function::named(&word) {
            self.expect(Token::Open)?;
            let mut arguments = Vec::new();
            let mut kinds = Vec::new();
            loop {
                let (argument, kind) = self.expression(depth + 1)?;
                arguments.push(argument);
                kinds.push(kind);
                match self.next_token()? {
                    Token::Comma => {}
                    Token::Close => break,
                    other => {
                        return Err(error(
                            line,
                            format!("tässä pitäs olla , tahi ) eikä {}", other.describe()),
                        ))
                    }
                }
            }
            let Some(kind) = function.result(&kinds) else {
                let offered: Vec<&str> = kinds.iter().map(|k| k.noun()).collect();
                return Err(error(
                    line,
                    format!("{word} ei huoli tämmösiä: ({})", offered.join(", ")),
                ));
            };
            return Ok((Expression::Call(function, arguments), kind));
        }
        if KEYWORDS.contains(&word.as_str()) {
            return Err(error(line, format!("tässä pitäs olla arvo eikä {word}")));
        }
        match self.declarations.iter().position(|d| d.name == word) {
            Some(variable) => Ok((
                Expression::Variable(variable),
                self.declarations[variable].kind,
            )),
            None => Err(error(line, format!("muuttujoo {word} ei oo olemassakaan"))),
        }
    }

    fn next_token(&mut self) -> Result<Token, SyntaxError> {
        let token = self
            .tokens
            .get(self.pos)
            .map(|(t, _)| t.clone())
            .ok_or_else(|| self.error_here("ohjelma loppuu kesken"))?;
        self.pos += 1;
        Ok(token)
    }

    fn expect(&mut self, wanted: Token) -> Result<(), SyntaxError> {
        if self.tokens.get(self.pos).map(|(t, _)| t) == Some(&wanted) {
            self.pos += 1;
            return Ok(());
        }
        Err(self.error_here(format!("tässä pitäs olla {}", wanted.describe())))
    }

    fn expect_word(&mut self, word: &str) -> Result<(), SyntaxError> {
        if self.at_word(word) {
            self.pos += 1;
            return Ok(());
        }
        Err(self.error_here(format!("tässä pitäs olla {word}")))
    }

    fn at_word(&self, word: &str) -> bool {
        self.word_at(self.pos) == Some(word)
    }

    fn word_at(&self, i: usize) -> Option<&str> {
        match self.tokens.get(i) {
            Some((Token::Word(w), _)) => Some(w.as_str()),
            _ => None,
        }
    }

    fn line(&self) -> usize {
        self.tokens
            .get(self.pos)
            .or_else(|| self.tokens.last())
            .map_or(1, |(_, line)| *line)
    }

    fn error_here(&self, message: impl Into<String>) -> SyntaxError {
        error(self.line(), message)
    }
}

fn partitive(kind: Type) -> &'static str {
    match kind {
        Type::Suottaapi => "lukua",
        Type::Suattaapi => "tekstiä",
    }
}

#[derive(Debug, Clone)]
enum Value {
    Number(i64),
    Text(Rc<str>),
}

enum Flow {
    Next,
    Break,
}

enum Stop {
    VoeRahma,
    HapyEndko,
    StepLimit,
    Io(io::Error),
}

impl From<io::Error> for Stop {
    fn from(error: io::Error) -> Self {
        Stop::Io(error)
    }
}

pub fn run(
    program: &Program,
    input: &mut dyn BufRead,
    output: &mut dyn Write,
    max_steps: Option<u64>,
) -> Result<i32, RunError> {
    let seed = RandomState::new().build_hasher().finish();
    run_seeded(program, input, output, max_steps, seed)
}

pub fn run_seeded(
    program: &Program,
    input: &mut dyn BufRead,
    output: &mut dyn Write,
    max_steps: Option<u64>,
    seed: u64,
) -> Result<i32, RunError> {
    let mut machine = Machine {
        variables: Vec::with_capacity(program.declarations.len()),
        memory: HashMap::new(),
        lost_memory: HashMap::new(),
        lottery: shuffled(seed),
        input,
        output,
        steps_left: max_steps,
    };
    let finished = machine.program(program);
    let flushed = machine.output.flush();
    match finished {
        Ok(()) | Err(Stop::HapyEndko) => flushed.map(|()| 0).map_err(RunError::Io),
        Err(Stop::VoeRahma) => flushed.map(|()| 1).map_err(RunError::Io),
        Err(Stop::StepLimit) => Err(RunError::StepLimit),
        Err(Stop::Io(error)) => Err(RunError::Io(error)),
    }
}

pub fn run_source(
    source: &str,
    input: &str,
    max_steps: Option<u64>,
) -> Result<Result<(String, i32), RunError>, SyntaxError> {
    let program = parse(source)?;
    let mut output = Vec::new();
    let mut input = input.as_bytes();
    Ok(run(&program, &mut input, &mut output, max_steps)
        .map(|code| (String::from_utf8_lossy(&output).into_owned(), code)))
}

struct Machine<'a> {
    variables: Vec<Value>,
    memory: HashMap<i64, i64>,
    lost_memory: HashMap<i64, i64>,
    lottery: u64,
    input: &'a mut dyn BufRead,
    output: &'a mut dyn Write,
    steps_left: Option<u64>,
}

impl Machine<'_> {
    fn program(&mut self, program: &Program) -> Result<(), Stop> {
        for declaration in &program.declarations {
            let value = self.evaluate(&declaration.value)?;
            self.variables.push(value);
        }
        self.statements(&program.main)?;
        Ok(())
    }

    fn step(&mut self) -> Result<(), Stop> {
        if let Some(left) = &mut self.steps_left {
            if *left == 0 {
                return Err(Stop::StepLimit);
            }
            *left -= 1;
        }
        Ok(())
    }

    fn voe_rahma(&mut self) -> Stop {
        match writeln!(self.output, "{VOE_RAHMA}") {
            Ok(()) => Stop::VoeRahma,
            Err(error) => Stop::Io(error),
        }
    }

    fn statements(&mut self, statements: &[Statement]) -> Result<Flow, Stop> {
        for statement in statements {
            if let Flow::Break = self.statement(statement)? {
                return Ok(Flow::Break);
            }
        }
        Ok(Flow::Next)
    }

    fn statement(&mut self, statement: &Statement) -> Result<Flow, Stop> {
        self.step()?;
        match statement {
            Statement::Helvata(value) => {
                let value = self.evaluate(value)?;
                self.say(&value)?;
                self.output.write_all(b"\n")?;
                Ok(Flow::Break)
            }
            Statement::Tokasta(value) => {
                let value = self.evaluate(value)?;
                self.say(&value)?;
                Ok(Flow::Next)
            }
            Statement::AntaaOlla => Ok(Flow::Break),
            Statement::VoeRahma => Err(self.voe_rahma()),
            Statement::HapyEndko => Err(Stop::HapyEndko),
            Statement::MenettaaMuistinsa => {
                self.lost_memory = std::mem::take(&mut self.memory);
                Ok(Flow::Next)
            }
            Statement::MuistiPalaileePatkittain => {
                for (cell, value) in std::mem::take(&mut self.lost_memory) {
                    let current = self.memory.entry(cell).or_insert(0);
                    if *current == 0 {
                        *current = value;
                    }
                }
                Ok(Flow::Next)
            }
            Statement::OllaVuan { variable, value } => {
                self.variables[*variable] = self.evaluate(value)?;
                Ok(Flow::Next)
            }
            Statement::Muistaakseni { cell, value } => {
                let cell = self.number(cell)?;
                let value = self.number(value)?;
                self.memory.insert(cell, value);
                Ok(Flow::Next)
            }
            Statement::Nimittain { subject, arms } => {
                let subject = self.number(subject)?;
                let start = arms
                    .iter()
                    .position(|a| a.label == Label::SuattaapiOllaEtta(subject))
                    .or_else(|| {
                        arms.iter()
                            .position(|a| a.label == Label::VuanSuattaapiOlla)
                    });
                if let Some(start) = start {
                    for arm in &arms[start..] {
                        if let Flow::Break = self.statements(&arm.body)? {
                            break;
                        }
                    }
                }
                Ok(Flow::Next)
            }
            Statement::AinaVuan { condition, body } => {
                while self.number(condition)? != 0 {
                    self.step()?;
                    if let Flow::Break = self.statements(body)? {
                        break;
                    }
                }
                Ok(Flow::Next)
            }
        }
    }

    fn say(&mut self, value: &Value) -> Result<(), Stop> {
        match value {
            Value::Number(n) => write!(self.output, "{n}")?,
            Value::Text(t) => self.output.write_all(t.as_bytes())?,
        }
        Ok(())
    }

    fn number(&mut self, expression: &Expression) -> Result<i64, Stop> {
        match self.evaluate(expression)? {
            Value::Number(n) => Ok(n),
            Value::Text(_) => unreachable!("the parser checks types"),
        }
    }

    fn text(&mut self, expression: &Expression) -> Result<Rc<str>, Stop> {
        match self.evaluate(expression)? {
            Value::Text(t) => Ok(t),
            Value::Number(_) => unreachable!("the parser checks types"),
        }
    }

    fn evaluate(&mut self, expression: &Expression) -> Result<Value, Stop> {
        Ok(match expression {
            Expression::Number(n) => Value::Number(*n),
            Expression::Text(t) => Value::Text(t.clone()),
            Expression::Variable(variable) => self.variables[*variable].clone(),
            Expression::Muistaakseni(cell) => {
                let cell = self.number(cell)?;
                Value::Number(self.memory.get(&cell).copied().unwrap_or(0))
            }
            Expression::Kuulemma => {
                self.output.flush()?;
                let mut line = Vec::new();
                self.input.read_until(b'\n', &mut line)?;
                if line.last() == Some(&b'\n') {
                    line.pop();
                }
                Value::Text(String::from_utf8_lossy(&line).into())
            }
            Expression::Call(function, arguments) => self.call(*function, arguments)?,
        })
    }

    fn call(&mut self, function: Function, arguments: &[Expression]) -> Result<Value, Stop> {
        let truth = |b: bool| Value::Number(i64::from(b));
        Ok(match function {
            Function::Ynnee => {
                let a = self.evaluate(&arguments[0])?;
                let b = self.evaluate(&arguments[1])?;
                match (a, b) {
                    (Value::Number(a), Value::Number(b)) => Value::Number(a.wrapping_add(b)),
                    (Value::Text(a), Value::Text(b)) => Value::Text(format!("{a}{b}").into()),
                    (Value::Text(a), Value::Number(b)) => Value::Text(format!("{a}{b}").into()),
                    (Value::Number(a), Value::Text(b)) => Value::Text(format!("{a}{b}").into()),
                }
            }
            Function::SamaSe | Function::Vahemman => {
                let a = self.evaluate(&arguments[0])?;
                let b = self.evaluate(&arguments[1])?;
                let less = function == Function::Vahemman;
                match (a, b) {
                    (Value::Number(a), Value::Number(b)) => {
                        truth(if less { a < b } else { a == b })
                    }
                    (Value::Text(a), Value::Text(b)) => truth(if less {
                        a.as_bytes() < b.as_bytes()
                    } else {
                        a == b
                    }),
                    _ => unreachable!("the parser checks types"),
                }
            }
            Function::Vahentee
            | Function::Kertoo
            | Function::Jakkaa
            | Function::Jiannos
            | Function::Seka
            | Function::Tahi => {
                let a = self.number(&arguments[0])?;
                let b = self.number(&arguments[1])?;
                match function {
                    Function::Vahentee => Value::Number(a.wrapping_sub(b)),
                    Function::Kertoo => Value::Number(a.wrapping_mul(b)),
                    Function::Jakkaa | Function::Jiannos if b == 0 => return Err(self.voe_rahma()),
                    Function::Jakkaa => Value::Number(a.wrapping_div(b)),
                    Function::Jiannos => Value::Number(a.wrapping_rem(b)),
                    Function::Seka => truth(a != 0 && b != 0),
                    _ => truth(a != 0 || b != 0),
                }
            }
            Function::EiOo => truth(self.number(&arguments[0])? == 0),
            Function::Pituus => {
                let text = self.text(&arguments[0])?;
                Value::Number(text.chars().count() as i64)
            }
            Function::Pala => {
                let text = self.text(&arguments[0])?;
                let start = self.number(&arguments[1])?.max(0);
                let count = self.number(&arguments[2])?.max(0);
                let piece: String = text
                    .chars()
                    .skip(usize::try_from(start).unwrap_or(usize::MAX))
                    .take(usize::try_from(count).unwrap_or(usize::MAX))
                    .collect();
                Value::Text(piece.into())
            }
            Function::Koodi => {
                let text = self.text(&arguments[0])?;
                Value::Number(text.chars().next().map_or(0, |c| i64::from(u32::from(c))))
            }
            Function::Merkki => {
                let code = self.number(&arguments[0])?;
                let text = u32::try_from(code)
                    .ok()
                    .and_then(char::from_u32)
                    .map(String::from)
                    .unwrap_or_default();
                Value::Text(text.into())
            }
            Function::Lottovoittaja => {
                let tickets = self.number(&arguments[0])?;
                if tickets <= 0 {
                    return Err(self.voe_rahma());
                }
                self.lottery ^= self.lottery << 13;
                self.lottery ^= self.lottery >> 7;
                self.lottery ^= self.lottery << 17;
                Value::Number((self.lottery % tickets as u64) as i64)
            }
            Function::TuplaUuno => match self.evaluate(&arguments[0])? {
                Value::Number(n) => Value::Number(n.wrapping_mul(2)),
                Value::Text(t) => Value::Text(format!("{t}{t}").into()),
            },
            Function::Luvuksi => {
                let text = self.text(&arguments[0])?;
                Value::Number(luvuksi(&text))
            }
        })
    }
}

fn luvuksi(text: &str) -> i64 {
    let trimmed = text.trim_matches([' ', '\t', '\r', '\n']);
    let (negative, digits) = match trimmed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, trimmed),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return 0;
    }
    match digits.parse::<i64>() {
        Ok(n) if negative => -n,
        Ok(n) => n,
        Err(_) => 0,
    }
}

pub fn run_json(source: &str, input: &str, max_steps: Option<u64>, seed: u64) -> String {
    let program = match parse(source) {
        Ok(program) => program,
        Err(error) => {
            return format!(
                "{{\"ok\":false,\"rivi\":{},\"viesti\":{},\"tulos\":\"\"}}",
                error.line,
                json_string(&error.message)
            )
        }
    };
    let mut output = Vec::new();
    let mut input = input.as_bytes();
    let result = run_seeded(&program, &mut input, &mut output, max_steps, seed);
    let output = json_string(&String::from_utf8_lossy(&output));
    match result {
        Ok(code) => format!("{{\"ok\":true,\"tulos\":{output},\"koodi\":{code}}}"),
        Err(error) => format!(
            "{{\"ok\":false,\"rivi\":0,\"viesti\":{},\"tulos\":{output}}}",
            json_string(&error.to_string())
        ),
    }
}

pub fn json_string(text: &str) -> String {
    let mut json = String::with_capacity(text.len() + 2);
    json.push('"');
    for c in text.chars() {
        match c {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            '\n' => json.push_str("\\n"),
            c if u32::from(c) < 0x20 || c == '\u{2028}' || c == '\u{2029}' => {
                json.push_str(&format!("\\u{:04x}", u32::from(c)))
            }
            c => json.push(c),
        }
    }
    json.push('"');
    json
}

fn shuffled(seed: u64) -> u64 {
    let mut mixed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (mixed ^ (mixed >> 31)).max(1)
}
