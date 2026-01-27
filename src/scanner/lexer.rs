use std::{
    any,
    iter::{Enumerate, Peekable},
    str::Chars,
};

use crate::{position::BytePos, scanner::tokens::{KEYWORDS, TokenData}};

use super::tokens::TokenKind;
use anyhow::anyhow;

#[derive(Debug)]
struct Token<'de> {
    pub kind: TokenKind,
    pub data: TokenData<'de>,
    pub pos: BytePos,
}

/// Scan and break the contents of the program into Tokens
#[derive(Debug)]
struct Parser<'a> {
    program: &'a str,
    iter: Peekable<Enumerate<Chars<'a>>>,
    tokens: Vec<Token<'a>>,
}

impl<'a> Scanner<'a> {
    pub fn new(program: &'a str) -> Self {
        Self {
            program,
            iter: program.chars().enumerate().peekable(),
            tokens: Vec::new(),
        }
    }

    /// Tokenize the program into a list of Tokens
    pub fn tokenize(mut self) -> anyhow::Result<Vec<Token<'a>>> {
        while let Some((idx, char)) = self.iter.next() {
            match char {
                '(' => self.tokens.push(Token::new(TokenType::LeftParen, idx, "(")),
                ')' => self
                    .tokens
                    .push(Token::new(TokenType::RightParen, idx, ")")),
                '{' => self.tokens.push(Token::new(TokenType::LeftBrace, idx, "{")),
                '}' => self
                    .tokens
                    .push(Token::new(TokenType::RightBrace, idx, "}")),
                ',' => self.tokens.push(Token::new(TokenType::Comma, idx, ",")),
                '.' => self.tokens.push(Token::new(TokenType::Dot, idx, ".")),
                '-' => self.tokens.push(Token::new(TokenType::Minus, idx, "-")),
                '+' => self.tokens.push(Token::new(TokenType::Plus, idx, "+")),
                ';' => self.tokens.push(Token::new(TokenType::Semicolon, idx, ";")),
                '*' => self.tokens.push(Token::new(TokenType::Star, idx, "*")),

                // Doubles
                '!' => self.add_conditional_token('=', idx, TokenType::BangEqual, TokenType::Bang),
                '=' => {
                    self.add_conditional_token('=', idx, TokenType::EqualEqual, TokenType::Equal)
                }
                '<' => self.add_conditional_token('=', idx, TokenType::LessEqual, TokenType::Less),
                '>' => self.add_conditional_token(
                    '=',
                    idx,
                    TokenType::GreaterEqual,
                    TokenType::Greater,
                ),

                // Division or Comment
                '/' => {
                    if self.iter.next_if(|&(_, c)| c == '/').is_some() {
                        self.consume_till('\n'); // Consume till the end of line and throw away the comment
                    } else {
                        self.tokens.push(Token::new(TokenType::Slash, idx, ""));
                    }
                }

                // Skip these
                ' ' | '\t' | '\r' => {}
                '\n' => { //  
                }

                // String literals
                '"' => {
                    self.handle_string(idx)?;
                }
                c if c.is_ascii_digit() => self.handle_number(idx),
                c if is_alpha(c) => self.handle_identifier(idx),
                _ => unreachable!(),
            }
        }

        Ok(self.tokens)
    }

    fn add_conditional_token(
        &mut self,
        expected: char,
        idx: usize,
        matched: TokenType,
        unmatched: TokenType,
    ) {
        if self.iter.next_if(|&(_, c)| c == expected).is_some() {
            self.tokens.push(Token::new(matched, idx, "!"))
        } else {
            self.tokens.push(Token::new(unmatched, idx, "!"))
        }
    }

    fn consume_till(&mut self, ch: char) {
        while self.iter.next_if(|&(_, c)| c != ch).is_some() {}
    }

    fn handle_string(&mut self, start: usize) -> anyhow::Result<()> {
        while let Some(&(idx, ch)) = self.iter.peek() {
            if ch == '"' {
                let substr = &self.program[start..idx];
                self.iter.next();
                self.tokens
                    .push(Token::new(TokenType::String, start, substr));
                return Ok(());
            }
            self.iter.next();
        }

        if self.iter.peek().is_none() {
            return Err(anyhow!("Unterminated string"));
        }
        Ok(())
    }

    fn handle_number(&mut self, start: usize) {
        let mut end = 0;
        while let Some(&(idx, ch)) = self.iter.peek()
            && ch.is_ascii_digit()
        {
            self.iter.next();
            end = idx;
        }

        // Is there a fractional part
        if let Some(&(_, ch)) = self.iter.peek()
            && ch == '.'
        {
            let mut iter = self.iter.clone();
            iter.next();

            if let Some(&(_, ch)) = iter.peek()
                && ch.is_ascii_digit()
            {
                self.iter.next(); // Consume the .
                while let Some(&(idx, ch)) = self.iter.peek()
                    && ch.is_ascii_digit()
                {
                    self.iter.next();
                    end = idx;
                }
            }
        }

        let substr = &self.program[start..=end];
        self.tokens
            .push(Token::new(TokenType::Number, start, substr));
    }

    fn handle_identifier(&mut self, start: usize) {
        let mut end = 0;
        while let Some((idx, _)) = self.iter.next_if(|&(_, c)| is_alpha_numeric(c)) {
            end = idx;
        }

        let substr = &self.program[start..=end];
        let token = if let Some(token) = KEYWORDS.get(substr) {
            Token::new(token.clone(), start, substr)
        } else {
            Token::new(TokenType::Identifier, start, substr)
        };

        self.tokens.push(token);
    }
}

fn is_alpha(ch: char) -> bool {
    match ch {
        'A'..='Z' | 'a'..='z' | '_' => true,
        _ => false,
    }
}

fn is_alpha_numeric(ch: char) -> bool {
    ch.is_ascii_digit() || is_alpha(ch)
}

#[cfg(test)]
mod tests {
    use super::Scanner;
    use crate::scanner::tokens::{Token, TokenType};

    fn scan_tokens<'a>(source: &'a str) -> Vec<Token<'a>> {
        Scanner::new(source)
            .tokenize()
            .expect("scanner should succeed")
    }

    fn token_types(tokens: &[Token<'_>]) -> Vec<TokenType> {
        tokens.iter().map(|token| token.typ.clone()).collect()
    }

    fn token_lexemes<'a>(tokens: &'a [Token<'a>]) -> Vec<&'a str> {
        tokens.iter().map(|token| token.lexme).collect()
    }

    #[test]
    fn tokenizes_single_character_tokens() {
        let tokens = scan_tokens("(){},.-+;*");
        let types = token_types(&tokens);
        let lexemes = token_lexemes(&tokens);

        assert_eq!(
            types,
            vec![
                TokenType::LeftParen,
                TokenType::RightParen,
                TokenType::LeftBrace,
                TokenType::RightBrace,
                TokenType::Comma,
                TokenType::Dot,
                TokenType::Minus,
                TokenType::Plus,
                TokenType::Semicolon,
                TokenType::Star,
            ]
        );
        assert_eq!(
            lexemes,
            vec!["(", ")", "{", "}", ",", ".", "-", "+", ";", "*"]
        );
    }

    #[test]
    fn tokenizes_bang_and_bang_equal() {
        let tokens = scan_tokens("!!=");
        let types = token_types(&tokens);

        assert_eq!(types, vec![TokenType::Bang, TokenType::BangEqual]);
    }

    #[test]
    fn token_positions_are_defaulted() {
        let tokens = scan_tokens("(");

        assert_eq!(tokens[0].pos, 0);
    }

    #[test]
    fn tokenizes_numbers() {
        let tokens = scan_tokens("123");
        let types = token_types(&tokens);

        assert_eq!(types, vec![TokenType::Number]);
    }

    #[test]
    fn tokenizes_identifiers() {
        let tokens = scan_tokens("alpha");
        let types = token_types(&tokens);

        assert_eq!(types, vec![TokenType::Identifier]);
    }

    #[test]
    fn tokenizes_keywords() {
        let tokens = scan_tokens("class");
        let types = token_types(&tokens);

        assert_eq!(types, vec![TokenType::Class]);
    }

    #[test]
    fn tokenizes_double_character_tokens() {
        let tokens = scan_tokens("!= == <= >= = < >");
        let types = token_types(&tokens);

        assert_eq!(
            types,
            vec![
                TokenType::BangEqual,
                TokenType::EqualEqual,
                TokenType::LessEqual,
                TokenType::GreaterEqual,
                TokenType::Equal,
                TokenType::Less,
                TokenType::Greater,
            ]
        );
    }

    #[test]
    fn tokenizes_numbers_and_decimals() {
        let tokens = scan_tokens("123 45.67");
        let types = token_types(&tokens);

        assert_eq!(types, vec![TokenType::Number, TokenType::Number]);
    }

    #[test]
    fn tokenizes_string_literal() {
        let tokens = scan_tokens("\"hello\"");
        let types = token_types(&tokens);

        assert_eq!(types, vec![TokenType::String]);
    }

    #[test]
    fn ignores_line_comments() {
        let tokens = scan_tokens("// comment\n+");
        let types = token_types(&tokens);

        assert_eq!(types, vec![TokenType::Plus]);
    }

    #[test]
    fn treats_slash_as_token_when_not_comment() {
        let tokens = scan_tokens("/ /");
        let types = token_types(&tokens);

        assert_eq!(types, vec![TokenType::Slash, TokenType::Slash]);
    }

    #[test]
    fn returns_error_for_unterminated_string() {
        let result = Scanner::new("\"unterminated").tokenize();

        assert!(result.is_err());
    }
}
