// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Lexical analysis for nGQL

use logos::Logos;

#[derive(Logos, Debug, Clone, PartialEq)]
pub enum Token {
    // Keywords
    #[token("CREATE")]
    Create,
    #[token("DROP")]
    Drop,
    #[token("ALTER")]
    Alter,
    #[token("DESCRIBE")]
    Describe,
    #[token("DESC")]
    Desc,
    #[token("SHOW")]
    Show,
    #[token("USE")]
    Use,
    #[token("SPACE")]
    Space,
    #[token("SPACES")]
    Spaces,
    #[token("TAG")]
    Tag,
    #[token("EDGE")]
    Edge,
    #[token("INDEX")]
    Index,
    #[token("REBUILD")]
    Rebuild,

    // Data manipulation
    #[token("INSERT")]
    Insert,
    #[token("UPDATE")]
    Update,
    #[token("DELETE")]
    Delete,
    #[token("UPSERT")]
    Upsert,
    #[token("FETCH")]
    Fetch,
    #[token("FIND")]
    Find,
    #[token("LOOKUP")]
    Lookup,
    #[token("MATCH")]
    Match,
    #[token("GO")]
    Go,

    // Clauses
    #[token("FROM")]
    From,
    #[token("TO")]
    To,
    #[token("OVER")]
    Over,
    #[token("WHERE")]
    Where,
    #[token("WHEN")]
    When,
    #[token("YIELD")]
    Yield,
    #[token("RETURN")]
    Return,
    #[token("WITH")]
    With,
    #[token("SET")]
    Set,
    #[token("ORDER")]
    Order,
    #[token("BY")]
    By,
    #[token("LIMIT")]
    Limit,
    #[token("OFFSET")]
    Offset,
    #[token("GROUP")]
    Group,
    #[token("AS")]
    As,

    // Types
    #[token("BOOL")]
    Bool,
    #[token("INT8")]
    Int8,
    #[token("INT16")]
    Int16,
    #[token("INT32")]
    Int32,
    #[token("INT64")]
    Int64,
    #[token("FLOAT")]
    Float,
    #[token("DOUBLE")]
    Double,
    #[token("STRING")]
    String,
    #[token("FIXED_STRING")]
    FixedString,
    #[token("TIMESTAMP")]
    Timestamp,
    #[token("DATE")]
    Date,
    #[token("TIME")]
    Time,
    #[token("DATETIME")]
    DateTime,
    #[token("GEOGRAPHY")]
    Geography,
    #[token("DURATION")]
    Duration,

    // Properties
    #[token("NULL")]
    Null,
    #[token("NOT")]
    Not,
    #[token("IF")]
    If,
    #[token("EXISTS")]
    Exists,
    #[token("DEFAULT")]
    Default,
    #[token("UNIQUE")]
    Unique,
    #[token("TTL")]
    Ttl,
    #[token("COLLATE")]
    Collate,

    // User management
    #[token("USER")]
    User,
    #[token("PASSWORD")]
    Password,
    #[token("ROLE")]
    Role,
    #[token("GOD")]
    God,
    #[token("ADMIN")]
    Admin,
    #[token("DBA")]
    Dba,
    #[token("GUEST")]
    Guest,
    #[token("GRANT")]
    Grant,
    #[token("REVOKE")]
    Revoke,
    #[token("ON")]
    On,

    // Operators
    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("*")]
    Star,
    #[token("/")]
    Slash,
    #[token("%")]
    Percent,
    #[token("=")]
    Eq,
    #[token("==")]
    EqEq,
    #[token("!=")]
    Neq,
    #[token("<")]
    Lt,
    #[token("<=")]
    Lte,
    #[token(">")]
    Gt,
    #[token(">=")]
    Gte,
    #[token("&&")]
    And,
    #[token("||")]
    Or,
    #[token("!")]
    NotOp,

    // Punctuation
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token(",")]
    Comma,
    #[token(".")]
    Dot,
    #[token(":")]
    Colon,
    #[token(";")]
    SemiColon,
    #[token("->")]
    Arrow,
    #[token("<-")]
    ReverseArrow,

    // Literals
    #[regex(r#""[^"]*""#, |lex| lex.slice().to_string())]
    StringLiteral(String),
    #[regex(r"'[^']*'", |lex| lex.slice().to_string())]
    SingleQuotedString(String),
    #[regex(r"-?[0-9]+", |lex| lex.slice().parse().ok())]
    Integer(i64),
    #[regex(r"-?[0-9]+\.[0-9]+", |lex| lex.slice().parse().ok())]
    FloatLiteral(f64),
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Identifier(String),

    // Boolean
    #[token("true")]
    True,
    #[token("false")]
    False,

    // Whitespace and comments
    #[regex(r"[ \t\r\n\f]+", logos::skip)]
    Error,

    // Comments
    #[regex(r"//.*", logos::skip)]
    #[regex(r"/\*[^*]*\*+(?:[^/*][^*]*\*+)*/", logos::skip)]
    Comment,
}

/// Token with location information
#[derive(Debug, Clone)]
pub struct LocatedToken {
    pub token: Token,
    pub line: usize,
    pub column: usize,
}

/// Lexer for nGQL
pub struct Lexer {
    input: String,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Lexer {
            input: input.to_string(),
        }
    }

    pub fn tokenize(&self) -> super::error::Result<Vec<LocatedToken>> {
        let mut tokens = Vec::new();
        let mut lex = Token::lexer(&self.input);

        while let Some(token) = lex.next() {
            match token {
                Ok(Token::Error) => {
                    let span = lex.span();
                    let error_msg = self.input[span.start..span.end].to_string();
                    return Err(super::ParseError::LexerError(format!(
                        "Unknown token at {}..{}: {}",
                        span.start, span.end, error_msg
                    )));
                }
                Ok(Token::Comment) => continue,
                Ok(t) => {
                    let span = lex.span();
                    tokens.push(LocatedToken {
                        token: t,
                        line: 0,  // TODO: track line numbers
                        column: span.start,
                    });
                }
                Err(_) => {
                    return Err(super::ParseError::LexerError("Lexer error".to_string()));
                }
            }
        }

        Ok(tokens)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keywords() {
        let lexer = Lexer::new("CREATE TAG IF NOT EXISTS");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens.len(), 5);
        assert_eq!(tokens[0].token, Token::Create);
        assert_eq!(tokens[1].token, Token::Tag);
    }

    #[test]
    fn test_literals() {
        let lexer = Lexer::new("123 45.67 \"hello\" 'world'");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].token, Token::Integer(123));
        assert_eq!(tokens[1].token, Token::FloatLiteral(45.67));
        assert_eq!(tokens[2].token, Token::StringLiteral("\"hello\"".to_string()));
        assert_eq!(tokens[3].token, Token::SingleQuotedString("'world'".to_string()));
    }
}
