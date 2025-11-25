# Rust Project Template

This template provides a comprehensive starting point for new Rust projects (both libraries and binaries), pre-configured with a set of senior-level best practices.

It is designed to help you ship robust, high-quality code from day one with zero boilerplate.

## Features

*   **Locked Toolchain**: `rust-toolchain.toml` pins the exact Rust version and components (`rustfmt`, `clippy`) for consistent builds.
*   **Strict Code Style**: `rustfmt.toml` ensures clean, idiomatic, and team-consistent formatting.
*   **Pedantic Lints**: `clippy.toml` enables stricter lints to catch common errors and enforce higher code quality.
*   **Dependency Hygiene**: `deny.toml` provides a `cargo-deny` configuration to audit dependencies for security vulnerabilities, maintenance status, and license compatibility.
*   **Full CI Pipeline**: A GitHub Actions workflow in `.github/workflows/ci.yml` automates:
    *   Formatting checks (`cargo fmt`)
    *   Strict linting (`cargo clippy`)
    *   Security auditing (`cargo audit`)
    *   Dependency policy checks (`cargo deny`)
    *   Fast testing with `cargo nextest`
    *   Test coverage reporting with `cargo tarpaulin` (failing if below 90%)
    *   Release build verification
*   **Scalable Module Structure**: A logical module layout in `src/` with a `prelude` pattern for organized and ergonomic imports.
*   **Type-Driven Design**: Includes an example of creating robust custom types in `src/models/email.rs`.

## How to Use

1.  **Create a New Project**: Create a new folder for your project.
2.  **Copy Template Files**: Copy all the files and directories from this template into your new project's folder.
3.  **Customize `Cargo.toml`**: Open `Cargo.toml` and change the `name` field from `"rust-template"` to your project's name.
4.  **Start Coding**: Begin developing your application logic in the `src/` directory.

## Credit

This template is based on the best practices and structure outlined by **Bogdan** in the video "[21+ Rust Pro Tips (That Will Change How You Code)](https://www.youtube.com/watch?v=53XYcpCgQWE&t=520s)".
