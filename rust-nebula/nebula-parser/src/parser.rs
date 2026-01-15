// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! nGQL parser

use super::{ast::*, error::*};
use std::collections::HashMap;
use super::lexer::{Lexer, LocatedToken, Token};

pub type ParseResult = Result<Statement>;

/// Parser for nGQL
pub struct Parser {
    tokens: Vec<LocatedToken>,
    pos: usize,
}

impl Parser {
    pub fn new(input: &str) -> Self {
        let lexer = Lexer::new(input);
        let tokens = lexer.tokenize().unwrap_or_default();
        Parser { tokens, pos: 0 }
    }

    pub fn parse(&mut self) -> ParseResult {
        if self.is_at_end() {
            return Err(ParseError::UnexpectedEOF);
        }

        let token = self.peek_token()?;

        match token {
            Token::Show => self.parse_show(),
            Token::Use => self.parse_use(),
            Token::Create => self.parse_create(),
            Token::Drop => self.parse_drop(),
            Token::Insert => self.parse_insert(),
            Token::Update => self.parse_update(),
            Token::Delete => self.parse_delete(),
            Token::Fetch => self.parse_fetch(),
            Token::Find => self.parse_find(),
            Token::Match => self.parse_match(),
            Token::Go => self.parse_go(),
            Token::Lookup => self.parse_lookup(),
            _ => Err(ParseError::UnexpectedToken(format!("{:?}", token))),
        }
    }

    fn parse_show(&mut self) -> ParseResult {
        self.consume_token(Token::Show)?;

        let token = self.peek_token()?;
        let stmt = match token {
            Token::Space | Token::Spaces => {
                self.advance();
                ShowStatement::Spaces
            }
            Token::Tag => {
                self.advance();
                ShowStatement::Tags
            }
            Token::Edge => {
                self.advance();
                ShowStatement::Edges
            }
            Token::User => {
                self.advance();
                ShowStatement::Users
            }
            _ => return Err(ParseError::UnexpectedToken(format!("{:?}", token))),
        };

        Ok(Statement::Show(stmt))
    }

    fn parse_use(&mut self) -> ParseResult {
        self.consume_token(Token::Use)?;
        let space_name = self.consume_identifier()?;
        Ok(Statement::Use(UseStatement { space: space_name }))
    }

    fn parse_create(&mut self) -> ParseResult {
        self.consume_token(Token::Create)?;

        let token = self.peek_token()?;
        match token {
            Token::Space => self.parse_create_space(),
            Token::Tag => self.parse_create_tag(),
            Token::Edge => self.parse_create_edge(),
            Token::Index => self.parse_create_index(),
            Token::User => self.parse_create_user(),
            _ => Err(ParseError::UnexpectedToken(format!("{:?}", token))),
        }
    }

    fn parse_create_space(&mut self) -> ParseResult {
        self.consume_token(Token::Space)?;
        let if_not_exists = self.parse_if_not_exists()?;

        let name = self.consume_identifier()?;

        // TODO: Parse partition_num, replica_factor, vid_type
        Ok(Statement::Create(CreateStatement::Space(
            CreateSpaceStatement {
                if_not_exists,
                name,
                partition_num: None,
                replica_factor: None,
                vid_type: None,
            },
        )))
    }

    fn parse_if_not_exists(&mut self) -> Result<bool> {
        if self.match_token(Token::If) {
            self.consume_token(Token::Not)?;
            self.consume_token(Token::Exists)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn parse_create_tag(&mut self) -> ParseResult {
        self.consume_token(Token::Tag)?;
        let if_not_exists = self.parse_if_not_exists()?;
        let name = self.consume_identifier()?;

        self.consume_token(Token::LParen)?;
        let props = self.parse_property_specs()?;
        self.consume_token(Token::RParen)?;

        Ok(Statement::Create(CreateStatement::Tag(
            CreateTagStatement {
                if_not_exists,
                name,
                props,
            },
        )))
    }

    fn parse_create_edge(&mut self) -> ParseResult {
        self.consume_token(Token::Edge)?;
        let if_not_exists = self.parse_if_not_exists()?;
        let name = self.consume_identifier()?;

        self.consume_token(Token::LParen)?;
        let props = self.parse_property_specs()?;
        self.consume_token(Token::RParen)?;

        Ok(Statement::Create(CreateStatement::Edge(
            CreateEdgeStatement {
                if_not_exists,
                name,
                props,
            },
        )))
    }

    fn parse_create_index(&mut self) -> ParseResult {
        self.consume_token(Token::Index)?;

        let token = self.peek_token()?;
        match token {
            Token::Tag => self.parse_create_tag_index(),
            Token::Edge => self.parse_create_edge_index(),
            _ => Err(ParseError::UnexpectedToken(format!("{:?}", token))),
        }
    }

    fn parse_create_tag_index(&mut self) -> ParseResult {
        self.consume_token(Token::Tag)?;
        let if_not_exists = self.parse_if_not_exists()?;
        let index_name = self.consume_identifier()?;
        self.consume_token(Token::On)?;
        self.consume_token(Token::Tag)?;
        let tag_name = self.consume_identifier()?;

        self.consume_token(Token::LParen)?;
        let props = self.parse_identifier_list()?;
        self.consume_token(Token::RParen)?;

        Ok(Statement::Create(CreateStatement::TagIndex(
            CreateTagIndexStatement {
                if_not_exists,
                index_name,
                tag_name,
                props,
            },
        )))
    }

    fn parse_create_edge_index(&mut self) -> ParseResult {
        self.consume_token(Token::Edge)?;
        let if_not_exists = self.parse_if_not_exists()?;
        let index_name = self.consume_identifier()?;
        self.consume_token(Token::On)?;
        self.consume_token(Token::Edge)?;
        let edge_name = self.consume_identifier()?;

        self.consume_token(Token::LParen)?;
        let props = self.parse_identifier_list()?;
        self.consume_token(Token::RParen)?;

        Ok(Statement::Create(CreateStatement::EdgeIndex(
            CreateEdgeIndexStatement {
                if_not_exists,
                index_name,
                edge_name,
                props,
            },
        )))
    }

    fn parse_create_user(&mut self) -> ParseResult {
        self.consume_token(Token::User)?;
        let if_not_exists = self.parse_if_not_exists()?;
        let username = self.consume_identifier()?;

        self.consume_token(Token::With)?;
        self.consume_token(Token::Password)?;
        let password = self.consume_string_literal()?;

        Ok(Statement::Create(CreateStatement::User(
            CreateUserStatement {
                if_not_exists,
                username,
                password,
            },
        )))
    }

    fn parse_if_exists(&mut self) -> Result<bool> {
        if self.match_token(Token::If) {
            self.consume_token(Token::Exists)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn parse_drop(&mut self) -> ParseResult {
        self.consume_token(Token::Drop)?;

        let token = self.peek_token()?;
        match token {
            Token::Space => self.parse_drop_space(),
            Token::Tag => self.parse_drop_tag(),
            Token::Edge => self.parse_drop_edge(),
            Token::Index => self.parse_drop_index(),
            Token::User => self.parse_drop_user(),
            _ => Err(ParseError::UnexpectedToken(format!("{:?}", token))),
        }
    }

    fn parse_drop_space(&mut self) -> ParseResult {
        self.consume_token(Token::Space)?;
        let if_exists = self.parse_if_exists()?;
        let name = self.consume_identifier()?;

        Ok(Statement::Drop(DropStatement::Space(
            DropSpaceStatement { if_exists, name },
        )))
    }

    fn parse_drop_tag(&mut self) -> ParseResult {
        self.consume_token(Token::Tag)?;
        let if_exists = self.parse_if_exists()?;
        let name = self.consume_identifier()?;

        Ok(Statement::Drop(DropStatement::Tag(
            DropTagStatement { if_exists, name },
        )))
    }

    fn parse_drop_edge(&mut self) -> ParseResult {
        self.consume_token(Token::Edge)?;
        let if_exists = self.parse_if_exists()?;
        let name = self.consume_identifier()?;

        Ok(Statement::Drop(DropStatement::Edge(
            DropEdgeStatement { if_exists, name },
        )))
    }

    fn parse_drop_index(&mut self) -> ParseResult {
        self.consume_token(Token::Index)?;

        let token = self.peek_token()?;
        match token {
            Token::Tag => self.parse_drop_tag_index(),
            Token::Edge => self.parse_drop_edge_index(),
            _ => Err(ParseError::UnexpectedToken(format!("{:?}", token))),
        }
    }

    fn parse_drop_tag_index(&mut self) -> ParseResult {
        self.consume_token(Token::Tag)?;
        let if_exists = self.parse_if_exists()?;
        let index_name = self.consume_identifier()?;

        Ok(Statement::Drop(DropStatement::TagIndex(
            DropTagIndexStatement { if_exists, index_name },
        )))
    }

    fn parse_drop_edge_index(&mut self) -> ParseResult {
        self.consume_token(Token::Edge)?;
        let if_exists = self.parse_if_exists()?;
        let index_name = self.consume_identifier()?;

        Ok(Statement::Drop(DropStatement::EdgeIndex(
            DropEdgeIndexStatement { if_exists, index_name },
        )))
    }

    fn parse_drop_user(&mut self) -> ParseResult {
        self.consume_token(Token::User)?;
        let if_exists = self.parse_if_exists()?;
        let username = self.consume_identifier()?;

        Ok(Statement::Drop(DropStatement::User(
            DropUserStatement { if_exists, username },
        )))
    }

    fn parse_insert(&mut self) -> ParseResult {
        self.consume_token(Token::Insert)?;
        // TODO: Implement full INSERT parsing
        Ok(Statement::Insert(InsertStatement {
            insert_type: InsertType::Vertex,
            space: None,
            vertices: Vec::new(),
        }))
    }

    fn parse_update(&mut self) -> ParseResult {
        self.consume_token(Token::Update)?;
        // TODO: Implement full UPDATE parsing
        Ok(Statement::Update(UpdateStatement {
            update_type: UpdateType::Vertex,
            space: None,
            vid: Expression::Literal(Literal::Int(0)),
            tag_name: None,
            edge_name: None,
            updates: HashMap::new(),
            conditions: None,
            yield_clause: None,
        }))
    }

    fn parse_delete(&mut self) -> ParseResult {
        self.consume_token(Token::Delete)?;
        // TODO: Implement full DELETE parsing
        Ok(Statement::Delete(DeleteStatement {
            delete_type: DeleteType::Vertex,
            space: None,
            vids: Vec::new(),
            conditions: None,
        }))
    }

    fn parse_fetch(&mut self) -> ParseResult {
        self.consume_token(Token::Fetch)?;
        // TODO: Implement full FETCH parsing
        Ok(Statement::Fetch(FetchStatement {
            fetch_type: FetchType::Vertex,
            space: None,
            vids: Vec::new(),
            tags: Vec::new(),
            yield_clause: None,
        }))
    }

    fn parse_find(&mut self) -> ParseResult {
        self.consume_token(Token::Find)?;
        // TODO: Implement full FIND parsing
        Ok(Statement::Find(FindStatement {
            find_type: FindType::Path,
            where_clause: None,
            yield_clause: None,
        }))
    }

    fn parse_match(&mut self) -> ParseResult {
        self.consume_token(Token::Match)?;
        // TODO: Implement full MATCH (Cypher) parsing
        Ok(Statement::Match(MatchStatement {
            pattern: Pattern::Path(PathPattern {
                start: NodePattern {
                    variable: None,
                    labels: Vec::new(),
                    props: HashMap::new(),
                },
                edges: Vec::new(),
            }),
            where_clause: None,
            return_clause: None,
        }))
    }

    fn parse_go(&mut self) -> ParseResult {
        self.consume_token(Token::Go)?;
        // TODO: Implement full GO parsing
        Ok(Statement::Go(GoStatement {
            from_clause: FromClause {
                vids: Vec::new(),
                src: None,
            },
            over_edges: Vec::new(),
            to_clause: ToClause {
                variable: String::new(),
                steps: StepClause::Exactly(1),
            },
            where_clause: None,
            yield_clause: YieldClause {
                columns: Vec::new(),
            },
        }))
    }

    fn parse_lookup(&mut self) -> ParseResult {
        self.consume_token(Token::Lookup)?;
        // TODO: Implement full LOOKUP parsing
        Ok(Statement::Lookup(LookupStatement {
            lookup_type: LookupType::Tag(String::new()),
            where_clause: None,
            yield_clause: YieldClause {
                columns: Vec::new(),
            },
        }))
    }

    fn parse_property_specs(&mut self) -> Result<Vec<PropertySpec>> {
        let mut props = Vec::new();

        loop {
            if self.peek_token()? == Token::RParen {
                break;
            }

            let name = self.consume_identifier()?;
            // nGQL doesn't use colon between name and type

            let data_type = self.parse_data_type()?;
            let nullable = self.match_token(Token::Null);

            // TODO: Parse DEFAULT value

            props.push(PropertySpec {
                name,
                data_type,
                nullable,
                default: None,
            });

            if !self.match_token(Token::Comma) {
                break;
            }
        }

        Ok(props)
    }

    fn parse_data_type(&mut self) -> Result<DataType> {
        let token = self.peek_token()?;

        Ok(match token {
            Token::Bool => {
                self.advance();
                DataType::Bool
            }
            Token::Int8 => {
                self.advance();
                DataType::Int8
            }
            Token::Int16 => {
                self.advance();
                DataType::Int16
            }
            Token::Int32 => {
                self.advance();
                DataType::Int32
            }
            Token::Int64 => {
                self.advance();
                DataType::Int64
            }
            Token::Float => {
                self.advance();
                DataType::Float
            }
            Token::Double => {
                self.advance();
                DataType::Double
            }
            Token::String => {
                self.advance();
                DataType::String
            }
            Token::Timestamp => {
                self.advance();
                DataType::Timestamp
            }
            Token::Date => {
                self.advance();
                DataType::Date
            }
            Token::Time => {
                self.advance();
                DataType::Time
            }
            Token::DateTime => {
                self.advance();
                DataType::DateTime
            }
            _ => {
                return Err(ParseError::InvalidSyntax(format!(
                    "Expected data type, found {:?}",
                    token
                )))
            }
        })
    }

    fn parse_identifier_list(&mut self) -> Result<Vec<String>> {
        let mut identifiers = Vec::new();

        loop {
            if self.peek_token()? == Token::RParen {
                break;
            }

            identifiers.push(self.consume_identifier()?);

            if !self.match_token(Token::Comma) {
                break;
            }
        }

        Ok(identifiers)
    }

    // Helper methods
    fn peek_token(&self) -> Result<Token> {
        if self.pos < self.tokens.len() {
            Ok(self.tokens[self.pos].token.clone())
        } else if self.pos == self.tokens.len() {
            Ok(Token::Comment)  // Placeholder for EOF
        } else {
            Err(ParseError::UnexpectedEOF)
        }
    }

    fn advance(&mut self) {
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
    }

    fn match_token(&mut self, expected: Token) -> bool {
        if let Ok(token) = self.peek_token() {
            if std::mem::discriminant(&token) == std::mem::discriminant(&expected) {
                self.advance();
                return true;
            }
        }
        false
    }

    fn consume_token(&mut self, expected: Token) -> Result<()> {
        if let Ok(token) = self.peek_token() {
            if std::mem::discriminant(&token) == std::mem::discriminant(&expected) {
                self.advance();
                return Ok(());
            }
        }
        Err(ParseError::UnexpectedToken(format!("{:?} expected", expected)))
    }

    fn consume_identifier(&mut self) -> Result<String> {
        let token = self.peek_token()?;
        match token {
            Token::Identifier(s) => {
                self.advance();
                Ok(s)
            }
            _ => Err(ParseError::UnexpectedToken(format!("Identifier expected, found {:?}", token))),
        }
    }

    fn consume_string_literal(&mut self) -> Result<String> {
        let token = self.peek_token()?;
        match token {
            Token::StringLiteral(s) => {
                self.advance();
                // Remove quotes
                Ok(s[1..s.len()-1].to_string())
            }
            _ => Err(ParseError::UnexpectedToken(format!("String literal expected, found {:?}", token))),
        }
    }

    fn is_at_end(&self) -> bool {
        self.pos >= self.tokens.len()
    }
}

// Convenience function
pub fn parse(input: &str) -> ParseResult {
    let mut parser = Parser::new(input);
    parser.parse()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_show_spaces() {
        let result = parse("SHOW SPACES");
        assert!(result.is_ok());
        match result.unwrap() {
            Statement::Show(ShowStatement::Spaces) => {}
            _ => panic!("Expected ShowSpaces"),
        }
    }

    #[test]
    fn test_parse_use_space() {
        let result = parse("USE my_space");
        assert!(result.is_ok());
        match result.unwrap() {
            Statement::Use(stmt) => {
                assert_eq!(stmt.space, "my_space");
            }
            _ => panic!("Expected Use statement"),
        }
    }

    #[test]
    fn test_parse_create_tag() {
        let result = parse("CREATE TAG player(name STRING, age INT64)");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_create_space() {
        let result = parse("CREATE SPACE IF NOT EXISTS my_space");
        assert!(result.is_ok());
        match result.unwrap() {
            Statement::Create(CreateStatement::Space(stmt)) => {
                assert_eq!(stmt.name, "my_space");
                assert!(stmt.if_not_exists);
            }
            _ => panic!("Expected CreateSpace"),
        }
    }
}
