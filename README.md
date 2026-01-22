# Rust Async REST API 🦀

A fully-featured REST API built with Rust and Actix-Web as part of my journey learning Rust for Solana development.

## Project Overview

This is my second major Rust project, designed to teach me async programming, web concepts, and advanced Rust patterns essential for Solana development.

## Features

- **Full CRUD Operations** - Create, Read, Update, Delete tasks
- **Async/Await** - Non-blocking concurrent request handling
- **Thread-Safe State** - Shared state management with `Arc<Mutex<T>>`
- **File Persistence** - Tasks survive server restarts
- **Input Validation** - Comprehensive data validation
- **Custom Error Handling** - Proper HTTP status codes and error messages
- **Structured Logging** - Request/response logging with configurable levels
- **Comprehensive Testing** - 11+ automated tests (unit + integration)
- **Library Structure** - Proper Rust project organization

## Tech Stack

- **Rust** - Systems programming language
- **Actix-Web 4.4** - High-performance async web framework
- **Tokio** - Async runtime
- **Serde** - Serialization/deserialization
- **UUID** - Unique ID generation
- **thiserror** - Custom error types
- **env_logger** - Logging infrastructure

## API Endpoints

```
GET    /health              Health check
GET    /tasks               List all tasks
GET    /tasks/{id}          Get specific task
POST   /tasks               Create new task
PUT    /tasks/{id}          Update task status
DELETE /tasks/{id}          Delete task
```

## Installation & Usage

### Prerequisites

- [Rust](https://rustup.rs/) (1.70+)

### Run the Server

```bash
# Clone the repository
git clone https://github.com/YOUR_USERNAME/rust-rest-api
cd rust-rest-api

# Run the server
cargo run
```

Server starts at `http://localhost:8080`

### Run Tests

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_create_task
```

### Example Requests

**Create a task:**

```bash
curl -X POST http://localhost:8080/tasks \
  -H "Content-Type: application/json" \
  -d '{"description": "Learn Solana development"}'
```

**Get all tasks:**

```bash
curl http://localhost:8080/tasks
```

**Update task status:**

```bash
curl -X PUT http://localhost:8080/tasks/{TASK_ID} \
  -H "Content-Type: application/json" \
  -d '{"status": "completed"}'
```

**Delete task:**

```bash
curl -X DELETE http://localhost:8080/tasks/{TASK_ID}
```

### Logging

Control log verbosity with `RUST_LOG`:

```bash
# Show only errors
RUST_LOG=error cargo run

# Show debug logs
RUST_LOG=debug cargo run

# Default (info level)
cargo run
```

## Project Structure

```
rust-rest-api/
├── src/
│   ├── lib.rs           # Library root (public API)
│   ├── main.rs          # Binary entry point
│   ├── handlers.rs      # Request handlers
│   ├── models.rs        # Data structures
│   ├── state.rs         # Application state
│   ├── storage.rs       # File persistence
│   ├── errors.rs        # Custom error types
│   └── validation.rs    # Input validation
├── tests/
│   └── integration_tests.rs  # API integration tests
├── Cargo.toml
└── README.md
```

## What I Learned

### Rust Concepts

- **Async/Await** - Understanding Futures and the Tokio runtime
- **Arc<Mutex<T>>** - Thread-safe shared state management
- **Error Handling** - Custom error types with `thiserror`
- **Traits** - Creating and implementing custom traits
- **Testing** - Unit tests, integration tests, and `#[cfg(test)]`
- **Module System** - Library vs binary structure
- **Lifetimes** - Managing borrowed data in async contexts

### Web Development

- **HTTP Protocol** - Methods, status codes, headers
- **REST API Design** - Resource-based endpoints
- **JSON Serialization** - Serde for data transformation
- **Request/Response Cycle** - How web servers work
- **Middleware Concepts** - Logging, CORS, etc.

### Advanced Patterns

- **Lock Management** - Preventing deadlocks with proper scoping
- **Validation Strategies** - Early validation, fail-fast
- **Test Isolation** - In-memory state for reliable tests
- **Conditional Compilation** - Test-specific behavior
- **Error Propagation** - `?` operator for clean error handling

## Key Insights for Solana Development

This project directly prepares me for Solana because:

1. **Async is Essential** - All Solana RPC calls are async

```rust
   // Similar to what I'll do in Solana
   let balance = client.get_balance(&pubkey).await?;
```

2. **State Management** - Solana programs manage account state

   - `Arc<Mutex<T>>` patterns apply to concurrent account access
   - Lock management prevents race conditions

3. **Serialization** - Solana uses Borsh (similar to Serde)

   - Account data must be serialized/deserialized
   - Same concepts, different library

4. **Error Handling** - Solana programs return custom errors

   - Same `thiserror` patterns
   - Proper error propagation with `?`

5. **Testing** - Solana programs require extensive testing
   - Similar test structure
   - Integration tests for program instructions

## Learning Journey

This is **Project #2** in my path to becoming a Solana developer:

1. ✅ **CLI Todo App** - Rust fundamentals, ownership, error handling
2. ✅ **REST API** (this project) - Async, web concepts, advanced patterns
3. 🎯 **Next: Solana Programs** - On-chain development

## Performance

- Handles concurrent requests efficiently (Actix-Web + Tokio)
- Thread-safe state management
- Non-blocking I/O
- Minimal latency for CRUD operations

## Validation Rules

- **Description**: 1-500 characters, cannot be empty
- **Task ID**: Must be valid UUID v4 format
- **Status**: Must be one of: `todo`, `inprogress`, `completed`

## Future Enhancements

- [ ] Add authentication (JWT)
- [ ] Add pagination for task lists
- [ ] Add filtering by status
- [ ] Add task search functionality
- [ ] Add due dates and priorities
- [ ] Add database (PostgreSQL) instead of JSON file
- [ ] Add Docker support
- [ ] Add CI/CD pipeline

## Contributing

This is a learning project, but feedback is welcome! Open an issue or PR.

## License

MIT License - feel free to use for learning!

## Acknowledgments

Built as part of my structured learning path toward Solana development. Special focus on concepts that directly translate to blockchain programming.

## Connect

Following my journey learning Rust and Solana:

- Twitter/X: [@eazicoder]
- GitHub: [@EaziCoder]
- Previous Project: [CLI Todo App](https://github.com/EaziCoder/rust-todo-cli)

---
