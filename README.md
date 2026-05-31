# Rust Todo CLI

A simple lightweight command-line todo app written in Rust.

## Features

- Add tasks
- Show tasks
- Remove tasks
- Save tasks to a file
- Load tasks automatically when the app starts
- Basic input validation

## How it works

The app stores tasks in a `Vec<String>` while running.

When the app starts, it loads tasks from `tasks.txt`.

When a task is added or removed, the app saves the updated list back to
`tasks.txt`.

## Run

```bash
cargo run
