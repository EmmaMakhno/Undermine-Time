//! The three readings that every build of the library `crates/sim` makes on the source text of
//! the simulation before the compiler reads it (A-CI.004): floating-point types and literals
//! (A-CI.022), rejected collection types (A-CI.023), and changeable values that live as long as
//! the program (A-CI.024). Each reading reads tokens, the units into which the Rust compiler
//! divides source text; the text inside a comment and inside a string is no token that a
//! reading reads (A-CI.022).
//!
//! `build.rs` and the tests in `crates/sim/tests` include this file. It is itself part of the
//! source text of the simulation (A-CI.022, first group), so it writes every name that a
//! reading rejects inside a string or a comment only.

/// The type names of A-CI.022.
const FLOATING_POINT_TYPE_NAMES: &[&str] = &["f16", "f32", "f64", "f128"];

/// The list of rejected collection types of A-CI.023.
const REJECTED_COLLECTION_TYPES: &[&str] = &["HashMap", "HashSet", "HashTable"];

/// The type names of part (b) of A-CI.024, beside the names that start with the prefix.
const CHANGEABLE_TYPE_NAMES: &[&str] = &[
    "Cell",
    "RefCell",
    "UnsafeCell",
    "OnceCell",
    "LazyCell",
    "Mutex",
    "RwLock",
    "OnceLock",
    "LazyLock",
];

/// The start of a type name of part (b) of A-CI.024.
const CHANGEABLE_TYPE_PREFIX: &str = "Atomic";

/// The macros of part (c) of A-CI.024.
const CHANGEABLE_MACROS: &[&str] = &["thread_local", "lazy_static"];

/// The punctuation tokens of more than one character, longest first, as the Rust compiler
/// joins them.
const JOINED_PUNCTUATION: &[&str] = &[
    "...", "..=", "<<=", ">>=", "..", "::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=",
    "-=", "*=", "/=", "%=", "^=", "&=", "|=", "<<", ">>",
];

/// The kind of a token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    /// An identifier or a keyword. A raw identifier `r#name` has the text `name`.
    Identifier,
    /// A lifetime or a label, such as `'a`.
    Lifetime,
    /// A number literal with its ending.
    Number,
    /// A string, byte string, C string, character or byte literal.
    Quoted,
    /// One punctuation token, such as `.`, `..`, `::` or `>>=`.
    Punctuation,
}

/// One token of Rust source text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    /// The text of the token; for a quoted literal, the text with its quotes.
    pub text: String,
    /// The line of the first character of the token, counted from 1.
    pub line: usize,
    /// True for a raw identifier `r#name`.
    pub raw: bool,
    /// For a number token: true if it is written with a decimal point, with an exponent, or with
    /// a type name of A-CI.022 as its ending, and not in base sixteen.
    pub floating_point_form: bool,
}

/// A place in the source text at which a reading fails.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The identifier of the rule whose reading fails.
    pub rule: &'static str,
    /// The line, counted from 1.
    pub line: usize,
    /// What stands there.
    pub what: String,
}

fn is_identifier_start(character: char) -> bool {
    character == '_' || character.is_alphabetic()
}

fn is_identifier_continue(character: char) -> bool {
    character == '_' || character.is_alphanumeric()
}

/// Divides Rust source text into tokens, as the Rust compiler does, and leaves out comments.
/// An unterminated comment, string or character ends at the end of the text; the compiler
/// reports it.
/// Rule: A-CI.022
pub fn tokens(source: &str) -> Vec<Token> {
    let mut lexer = Lexer {
        characters: source.chars().collect(),
        position: 0,
        line: 1,
        tokens: Vec::new(),
    };
    lexer.run();
    lexer.tokens
}

struct Lexer {
    characters: Vec<char>,
    position: usize,
    line: usize,
    tokens: Vec<Token>,
}

impl Lexer {
    fn peek(&self, offset: usize) -> Option<char> {
        self.characters.get(self.position + offset).copied()
    }

    fn peek_is(&self, offset: usize, character: char) -> bool {
        self.peek(offset) == Some(character)
    }

    fn bump(&mut self) -> Option<char> {
        let character = self.peek(0)?;
        self.position += 1;
        if character == '\n' {
            self.line += 1;
        }
        Some(character)
    }

    fn eat_while(&mut self, accept: impl Fn(char) -> bool) {
        while self.peek(0).is_some_and(&accept) {
            self.bump();
        }
    }

    fn text_from(&self, start: usize) -> String {
        self.characters[start..self.position].iter().collect()
    }

    fn push(&mut self, kind: TokenKind, start: usize, line: usize) {
        let text = self.text_from(start);
        self.tokens.push(Token {
            kind,
            text,
            line,
            raw: false,
            floating_point_form: false,
        });
    }

    fn run(&mut self) {
        // A first line that starts with `#!` and is no inner attribute is a shebang line.
        if self.peek_is(0, '#') && self.peek_is(1, '!') && !self.peek_is(2, '[') {
            self.eat_while(|character| character != '\n');
        }
        while let Some(character) = self.peek(0) {
            let start = self.position;
            let line = self.line;
            if character.is_whitespace() {
                self.bump();
            } else if character == '/' && self.peek_is(1, '/') {
                self.eat_while(|character| character != '\n');
            } else if character == '/' && self.peek_is(1, '*') {
                self.block_comment();
            } else if character == '"' {
                self.double_quoted();
                self.push(TokenKind::Quoted, start, line);
            } else if character == '\'' {
                self.lifetime_or_character(start, line);
            } else if character.is_ascii_digit() {
                self.number(start, line);
            } else if is_identifier_start(character) {
                self.identifier_or_prefixed_literal(start, line);
            } else {
                self.punctuation(start, line);
            }
        }
    }

    /// A block comment; block comments nest.
    fn block_comment(&mut self) {
        self.bump();
        self.bump();
        let mut depth: usize = 1;
        while depth > 0 {
            match self.bump() {
                None => return,
                Some('/') if self.peek_is(0, '*') => {
                    self.bump();
                    depth += 1;
                }
                Some('*') if self.peek_is(0, '/') => {
                    self.bump();
                    depth -= 1;
                }
                Some(_) => {}
            }
        }
    }

    /// A string between double quotes, from its opening quote, with its ending.
    fn double_quoted(&mut self) {
        self.bump();
        while let Some(character) = self.bump() {
            match character {
                '\\' => {
                    self.bump();
                }
                '"' => break,
                _ => {}
            }
        }
        self.literal_ending();
    }

    /// A raw string, from the first `#` or the opening quote after its prefix, with its ending.
    fn raw_string(&mut self) {
        let mut hashes: usize = 0;
        while self.peek_is(0, '#') {
            self.bump();
            hashes += 1;
        }
        if !self.peek_is(0, '"') {
            return;
        }
        self.bump();
        while let Some(character) = self.bump() {
            if character == '"' && (0..hashes).all(|offset| self.peek_is(offset, '#')) {
                for _ in 0..hashes {
                    self.bump();
                }
                break;
            }
        }
        self.literal_ending();
    }

    /// The rest of a character or byte literal after its opening quote, as the Rust compiler
    /// reads it.
    fn single_quoted_rest(&mut self) {
        if self.peek_is(1, '\'') && !self.peek_is(0, '\\') {
            self.bump();
            self.bump();
        } else {
            loop {
                match self.peek(0) {
                    None => break,
                    Some('\'') => {
                        self.bump();
                        break;
                    }
                    Some('/') => break,
                    Some('\n') if !self.peek_is(1, '\'') => break,
                    Some('\\') => {
                        self.bump();
                        self.bump();
                    }
                    Some(_) => {
                        self.bump();
                    }
                }
            }
        }
        self.literal_ending();
    }

    /// The ending of a literal: an identifier that follows it directly.
    fn literal_ending(&mut self) {
        if self.peek(0).is_some_and(is_identifier_start) {
            self.eat_while(is_identifier_continue);
        }
    }

    fn lifetime_or_character(&mut self, start: usize, line: usize) {
        self.bump();
        let can_be_lifetime = !self.peek_is(1, '\'')
            && self.peek(0).is_some_and(|character| {
                is_identifier_start(character) || character.is_ascii_digit()
            });
        if !can_be_lifetime {
            self.single_quoted_rest();
            self.push(TokenKind::Quoted, start, line);
            return;
        }
        self.bump();
        self.eat_while(is_identifier_continue);
        if self.peek_is(0, '\'') {
            self.bump();
            self.literal_ending();
            self.push(TokenKind::Quoted, start, line);
        } else {
            self.push(TokenKind::Lifetime, start, line);
        }
    }

    fn eat_decimal_digits(&mut self) -> bool {
        let start = self.position;
        self.eat_while(|character| character.is_ascii_digit() || character == '_');
        self.position > start
    }

    fn eat_exponent(&mut self) {
        if self.peek_is(0, '+') || self.peek_is(0, '-') {
            self.bump();
        }
        self.eat_decimal_digits();
    }

    /// A number literal, as the Rust compiler divides it: a prefix of its base, its digits, a
    /// decimal point with digits, an exponent, and its ending.
    fn number(&mut self, start: usize, line: usize) {
        let first = self.bump();
        let mut base_sixteen = false;
        if first == Some('0') {
            match self.peek(0) {
                Some('x') => {
                    self.bump();
                    base_sixteen = true;
                    self.eat_while(|character| character.is_ascii_hexdigit() || character == '_');
                }
                Some('o') | Some('b') => {
                    self.bump();
                    self.eat_decimal_digits();
                }
                _ => {
                    self.eat_decimal_digits();
                }
            }
        } else {
            self.eat_decimal_digits();
        }
        let mut decimal_point = false;
        let mut exponent = false;
        match self.peek(0) {
            // A point that a second point or an identifier follows is a range or a field.
            Some('.')
                if !self.peek_is(1, '.') && !self.peek(1).is_some_and(is_identifier_start) =>
            {
                self.bump();
                decimal_point = true;
                if self
                    .peek(0)
                    .is_some_and(|character| character.is_ascii_digit())
                {
                    self.eat_decimal_digits();
                    if self.peek_is(0, 'e') || self.peek_is(0, 'E') {
                        self.bump();
                        exponent = true;
                        self.eat_exponent();
                    }
                }
            }
            Some('e') | Some('E') => {
                self.bump();
                exponent = true;
                self.eat_exponent();
            }
            _ => {}
        }
        self.literal_ending();
        let text = self.text_from(start);
        let type_name_ending = FLOATING_POINT_TYPE_NAMES
            .iter()
            .any(|name| text.ends_with(name));
        let floating_point_form = !base_sixteen && (decimal_point || exponent || type_name_ending);
        self.tokens.push(Token {
            kind: TokenKind::Number,
            text,
            line,
            raw: false,
            floating_point_form,
        });
    }

    fn identifier_or_prefixed_literal(&mut self, start: usize, line: usize) {
        let first = self.peek(0);
        let second = self.peek(1);
        let third = self.peek(2);
        let starts_raw_string =
            |character: Option<char>| matches!(character, Some('"') | Some('#'));
        match (first, second) {
            (Some('r'), Some('#')) if third.is_some_and(is_identifier_start) => {
                self.bump();
                self.bump();
                let name_start = self.position;
                self.eat_while(is_identifier_continue);
                let text = self.text_from(name_start);
                self.tokens.push(Token {
                    kind: TokenKind::Identifier,
                    text,
                    line,
                    raw: true,
                    floating_point_form: false,
                });
            }
            (Some('r'), _) if starts_raw_string(second) => {
                self.bump();
                self.raw_string();
                self.push(TokenKind::Quoted, start, line);
            }
            (Some('b'), Some('r')) | (Some('c'), Some('r')) if starts_raw_string(third) => {
                self.bump();
                self.bump();
                self.raw_string();
                self.push(TokenKind::Quoted, start, line);
            }
            (Some('b'), Some('"')) | (Some('c'), Some('"')) => {
                self.bump();
                self.double_quoted();
                self.push(TokenKind::Quoted, start, line);
            }
            (Some('b'), Some('\'')) => {
                self.bump();
                self.bump();
                self.single_quoted_rest();
                self.push(TokenKind::Quoted, start, line);
            }
            _ => {
                self.eat_while(is_identifier_continue);
                self.push(TokenKind::Identifier, start, line);
            }
        }
    }

    fn punctuation(&mut self, start: usize, line: usize) {
        let joined = JOINED_PUNCTUATION.iter().find(|joined| {
            joined
                .chars()
                .enumerate()
                .all(|(offset, character)| self.peek_is(offset, character))
        });
        match joined {
            Some(joined) => {
                for _ in joined.chars() {
                    self.bump();
                }
            }
            None => {
                self.bump();
            }
        }
        self.push(TokenKind::Punctuation, start, line);
    }
}

fn is_keyword(token: &Token, keyword: &str) -> bool {
    token.kind == TokenKind::Identifier && !token.raw && token.text == keyword
}

fn is_punctuation(token: Option<&Token>, text: &str) -> bool {
    token.is_some_and(|token| token.kind == TokenKind::Punctuation && token.text == text)
}

/// The reading of A-CI.022: every token that is a floating-point type name, and every number
/// token of floating-point form that does not stand directly after a token that is one dot.
/// Rule: A-CI.022
pub fn floating_point_findings(tokens: &[Token]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        let type_name = token.kind == TokenKind::Identifier
            && FLOATING_POINT_TYPE_NAMES.contains(&token.text.as_str());
        let after_one_dot = index
            .checked_sub(1)
            .is_some_and(|previous| is_punctuation(tokens.get(previous), "."));
        let literal =
            token.kind == TokenKind::Number && token.floating_point_form && !after_one_dot;
        if type_name {
            findings.push(Finding {
                rule: "A-CI.022",
                line: token.line,
                what: format!("the floating-point type `{}`", token.text),
            });
        } else if literal {
            findings.push(Finding {
                rule: "A-CI.022",
                line: token.line,
                what: format!("the floating-point literal `{}`", token.text),
            });
        }
    }
    findings
}

/// The reading of A-CI.023: every identifier that equals a name of the list of rejected
/// collection types or ends with one of them.
/// Rule: A-CI.023
pub fn collection_findings(tokens: &[Token]) -> Vec<Finding> {
    tokens
        .iter()
        .filter(|token| {
            token.kind == TokenKind::Identifier
                && REJECTED_COLLECTION_TYPES
                    .iter()
                    .any(|name| token.text.ends_with(name))
        })
        .map(|token| Finding {
            rule: "A-CI.023",
            line: token.line,
            what: format!("the rejected collection type `{}`", token.text),
        })
        .collect()
}

/// The identifiers of the type of an item `static` whose name stands at `name_index`: the
/// tokens after the colon up to the `=` or the `;` that ends the type.
fn static_type_identifiers(tokens: &[Token], name_index: usize) -> Vec<&Token> {
    let mut identifiers = Vec::new();
    if tokens
        .get(name_index)
        .is_none_or(|token| token.kind != TokenKind::Identifier)
        || !is_punctuation(tokens.get(name_index + 1), ":")
    {
        return identifiers;
    }
    let mut angle_depth: usize = 0;
    let mut bracket_depth: usize = 0;
    for token in &tokens[name_index + 2..] {
        if token.kind == TokenKind::Identifier {
            identifiers.push(token);
            continue;
        }
        if token.kind != TokenKind::Punctuation {
            continue;
        }
        let at_top = angle_depth == 0 && bracket_depth == 0;
        let count_of = |sign: char| {
            token
                .text
                .chars()
                .filter(|character| *character == sign)
                .count()
        };
        match token.text.as_str() {
            "=" | ";" if at_top => break,
            "(" | "[" | "{" => bracket_depth += 1,
            ")" | "]" | "}" => match bracket_depth.checked_sub(1) {
                Some(depth) => bracket_depth = depth,
                None => break,
            },
            "<" | "<<" => angle_depth += count_of('<'),
            // `>=` and `>>=` close the type and start its value, as the compiler splits them.
            ">" | ">=" | ">>" | ">>=" => {
                angle_depth = angle_depth.saturating_sub(count_of('>'));
                if token.text.ends_with('=') && angle_depth == 0 && bracket_depth == 0 {
                    break;
                }
            }
            _ => {}
        }
    }
    identifiers
}

/// The reading of A-CI.024: (a) an item `static` declared with `mut`; (b) an item `static` whose
/// type holds a type name that starts with the prefix or is one of the listed names; (c) a use of
/// one of the two macros. An item `static` inside a function is read like one outside every
/// function.
/// Rule: A-CI.024
pub fn changeable_static_findings(tokens: &[Token]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if is_keyword(token, "static") {
            let mut name_index = index + 1;
            if tokens
                .get(name_index)
                .is_some_and(|next| is_keyword(next, "mut"))
            {
                findings.push(Finding {
                    rule: "A-CI.024",
                    line: token.line,
                    what: "an item `static` declared with `mut`".to_string(),
                });
                name_index += 1;
            }
            for identifier in static_type_identifiers(tokens, name_index) {
                let name = identifier.text.as_str();
                if name.starts_with(CHANGEABLE_TYPE_PREFIX) || CHANGEABLE_TYPE_NAMES.contains(&name)
                {
                    findings.push(Finding {
                        rule: "A-CI.024",
                        line: identifier.line,
                        what: format!("an item `static` whose type holds `{name}`"),
                    });
                }
            }
        }
        let macro_use = token.kind == TokenKind::Identifier
            && CHANGEABLE_MACROS.contains(&token.text.as_str())
            && is_punctuation(tokens.get(index + 1), "!");
        if macro_use {
            findings.push(Finding {
                rule: "A-CI.024",
                line: token.line,
                what: format!("a use of the macro `{}`", token.text),
            });
        }
    }
    findings
}

/// The three readings of one file, in the order of A-CI.022, A-CI.023 and A-CI.024.
/// Rule: A-CI.022, A-CI.023, A-CI.024
pub fn all_findings(source: &str) -> Vec<Finding> {
    let tokens = tokens(source);
    let mut findings = floating_point_findings(&tokens);
    findings.extend(collection_findings(&tokens));
    findings.extend(changeable_static_findings(&tokens));
    findings
}
