# Luxor

A simple, easy-to-use lexer generator that can split generic source string into token stream.

Below is a simple example. You can also see an example of a recursive descent parser with error reporting that uses Luxor here: [elf-linker/parser.rs](https://github.com/aimannajjar/elf-linker/blob/main/src/script/parser.rs)


```rust
use luxor::{Luxor, Lex, Lexer, Tokenizer};

// --------- Define your language tokens ------
#[derive(Luxor, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    /* Keywords */
    #[token(keyword = "import")]
    Import,

    /* Delimiters */
    #[token(delimiter = '{')]
    LeftBrace,

    #[token(delimiter = '}')]
    RightBrace,

    #[token(delimiter = '=')]
    Equals,

    #[token(delimiter = ':')]
    Colon,

    #[token(delimiter = ';')]
    Semicolon,

    #[token(delimiter = ',')]
    Comma,

    /* Literals */
    #[token(string)]
    String,

    #[token(hex)]
    Hex,

    #[token(decimal)]
    Decimal,

    #[token(identifier)]
    Identifier,

    /* Marker Tokens */
    #[token(eof)] // optional - if unset, it will return EOF as an error
    EOF,

}

// ----------- Using the Lexer ------------
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let src = "
            import utils;
            MyDoc = { 
                Field1: \"This is a string literal\", 
                Field2: 0xDEADBEEF,
            };
        ";
    let mut lexer = Lexer::from_source(src);
    loop {
        match lexer.next_token() {
            Ok(token) if token.token_type == TokenType::EOF => break,
            Ok(token) => println!("Token: {:?} = {:?} ", token.token_type, token.slice),
            Err(e) if e == luxor::Error::EOF => break, // only needed if you haven't defined an EOF token
            Err(e) => {
                println!("Error: {}", e);
                return Err(e.into());
            }
        }
    }

    /* OUTPUT:
     * -------
     * Token: Import = "import"
     * Token: Identifier = "utils"
     * Token: Semicolon = ";"
     * Token: Identifier = "MyDoc"
     * Token: Equals = "="
     * Token: LeftBrace = "{"
     * Token: Identifier = "Field1"
     * Token: Colon = ":"
     * Token: String = "\"This is a string literal\""
     * Token: Comma = ","
     * Token: Identifier = "Field2"
     * Token: Colon = ":"
     * Token: Hex = "0xDEADBEEF"
     * Token: Comma = ","
     * Token: RightBrace = "}"
     * Token: Semicolon = ";"
     ***/

    Ok(())
}

```

The crate is available on crates.io registry and can be installed as follows:

```sh
cargo add luxor
```

