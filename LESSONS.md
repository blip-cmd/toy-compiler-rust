# Lessons Learnt

A running log mapping compiler lecture topics and Rust concepts to the files that implement them.

## Level 1 (`v0.1`): Integer Arithmetic Calculator

### Compiler concepts to code

| Lecture topic | File | What was learnt |
|---|---|---|
| Language specification | `docs/spec.md` | Define valid and invalid inputs up front before writing code so every stage knows what it must accept and reject. |
| Tokens, lexemes, and coordinates | `src/token.rs` | Store 1-based `(line, col)` on every token at scan time; later stages no longer see raw characters or whitespace. |
| Scanning and maximal munch | `src/lexer.rs` | Keep one `advance()` method as the single place that updates `pos`, `line`, and `col`. Scan full multi-digit integers greedily (`12` is one `Int(12)`, whereas `1 2` is two separate tokens). |
| Diagnostics as values | `src/lexer.rs` | Return `Result<T, CompileError>` instead of panicking, and render caret (`^`) diagnostics pointing at the exact column. |
| Context-free grammar (CFG) | `docs/grammar.ebnf` | Layer grammar rules (`expr -> term -> primary`) so tighter operators (`*`, `/`) sit deeper in the tree than looser ones (`+`, `-`), and brackets `"(" expr ")"` reset back to the top rule. |
| Abstract Syntax Tree (AST) | `src/ast.rs` | Represent expressions as a recursive tree (`Expr::Int` and `Expr::Binary`) so evaluation order is encoded in the shape of the tree itself. |
| Recursive descent and associativity | `src/parser.rs` | Each grammar rule becomes one method (`parse_expr`, `parse_term`, `parse_primary`). Using a `loop` (instead of right-recursion) groups same-level operators left to right (`(8 - 3) - 2`). A top-level `parse()` checks for `TokenKind::Eof` so leftover tokens like `1 + 2 )` or `1 2` are rejected. |
| Bottom-up tree-walking evaluation | `src/eval.rs` | Recursively evaluate `left` and `right` children before applying `op`, using checked arithmetic (`checked_add`, etc.) and an explicit `r == 0` check for runtime safety. |
| Stage observability and golden tests | `src/main.rs`, `tests/golden.rs`, `.github/workflows/ci.yml` | Keep stages decoupled (`Source -> Tokens -> AST -> Value`) with `--dump-tokens` and `--dump-ast`, golden test suites for both the lexer and full pipeline, and CI running `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`. |

### Rust concepts learnt along the way

- **`Box<Expr>` for recursive types:** Recursive enums cannot live inline on the stack because their compile-time size would be infinite; `Box<Expr>` puts a fixed-size pointer on the stack owning a heap allocation.
- **`Copy` vs move (`Clone`):** Small stack-only values like `BinOp` can derive `Copy`; heap-owning types like `Expr` move on `=` (catching double-use at compile time) and use `.clone()` for explicit deep copies.
- **Tuple vs struct enum variants:** `Int(i64)` uses positional `()` fields; `Binary { op, left, right }` uses named `{}` fields for clarity (neither `()` nor `{}` chooses stack vs heap; `Box` does).
- **Borrowing (`&Token`) and dereferencing (`*n`):** `&` looks at a value without moving it out of a `Vec`; `*n` reads the underlying `i64` back out of `&i64`.
- **`?` vs `.unwrap()`:** `.unwrap()` panics (crashes) on `Err`, whereas `?` returns `Err(e)` early to the caller without crashing.
- **`cargo fmt` vs `cargo clippy`:** `fmt` only formats visual whitespace and layout; `clippy` inspects types and logic for bugs and non-idiomatic patterns.
