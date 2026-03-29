# Pet Project Learning Guide: Patterns You've Built

This document is a **cheat sheet** of everything you've learned and can reuse in every project.

---

## Table of Patterns

1. [Input Validation with Traits](#input-validation-with-traits)
2. [Custom Error Types](#custom-error-types)
3. [Structured Logging](#structured-logging)
4. [RAII Pattern for Logging](#raii-pattern-for-logging)
5. [Rate Limiting Design](#rate-limiting-design)

---

## Input Validation with Traits

**File:** `src-tauri/src/models/validators.rs`

### Pattern
```rust
pub trait ValidateInput {
    fn validate(&self) -> ValidateResult<()>;
}
```

### Why This Pattern
- **Reusable**: Define once per struct, use everywhere
- **Composable**: Chain validators (validate_email() && validate_length())
- **Testable**: Easy unit tests per validator
- **Self-documenting**: Validation rules live with the struct

### Copy-Paste Template
```rust
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct MyRequest {
    pub field: String,
}

impl ValidateInput for MyRequest {
    fn validate(&self) -> ValidateResult<()> {
        // Check 1: Not empty
        if self.field.is_empty() {
            return Err(ValidationError {
                field: "field".into(),
                reason: "Cannot be empty".into(),
            });
        }

        // Check 2: Length
        if self.field.len() > 100 {
            return Err(ValidationError {
                field: "field".into(),
                reason: "Too long (max 100)".into(),
            });
        }

        // Check 3: Format with regex
        if !YOUR_REGEX.is_match(&self.field) {
            return Err(ValidationError {
                field: "field".into(),
                reason: "Invalid format".into(),
            });
        }

        Ok(())
    }
}

// Usage in command:
#[tauri::command]
pub async fn my_command(req: MyRequest) -> Result<String, String> {
    req.validate().map_err(|e| e.to_string())?;
    // Now safe to use req
}
```

### When to Use
- ✅ Any time you receive external input (HTTP, IPC, files)
- ✅ When validation logic is complex
- ✅ When you want validation testable separately

### Common Validators
```rust
lazy_static! {
    static ref URL_RE: Regex = Regex::new(r"https?://").unwrap();
    static ref EMAIL_RE: Regex = Regex::new(r"^[^@]+@[^@]+$").unwrap();
    static ref UUID_RE: Regex = Regex::new(r"^[a-f0-9\-]{36}$").unwrap();
    static ref NUMERIC_RE: Regex = Regex::new(r"^\d+$").unwrap();
}
```

---

## Custom Error Types

**File:** `src-tauri/src/models/errors.rs`

### Pattern
```rust
pub enum AppError {
    ValidationFailed(String),
    Unauthorized(String),
    SpotifyApi { status: u16, message: String },
    DatabaseError(String),
}

impl AppError {
    pub fn user_message(&self) -> String { /* generic, safe */ }
    pub fn internal_message(&self) -> String { /* detailed, logged */ }
}
```

### Why This Pattern
- **Security**: Separate user messages from internal details
- **Debugging**: Keep full error context for logs
- **Consistency**: All errors follow same structure
- **Conversion**: Implement `From<T>` to auto-convert error types

### Copy-Paste Template
```rust
#[derive(Debug, Clone)]
pub enum MyAppError {
    // Your error variants here
    NotFound(String),
    Unauthorized(String),
    InternalError(String),
}

impl std::fmt::Display for MyAppError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            MyAppError::NotFound(_) => write!(f, "Resource not found"),
            MyAppError::Unauthorized(_) => write!(f, "Not authorized"),
            MyAppError::InternalError(_) => write!(f, "Internal error"),
        }
    }
}

// Auto-convert from common errors
impl From<sqlx::Error> for MyAppError {
    fn from(err: sqlx::Error) -> Self {
        tracing::error!("DB error: {}", err);  // Log internal detail
        MyAppError::InternalError("Database error".into())  // Generic message
    }
}

// Convert to String for Tauri result
fn to_tauriresult<T>(result: Result<T, MyAppError>) -> Result<T, String> {
    result.map_err(|e| e.to_string())
}
```

### Key Methods
- `user_message()` — What the frontend sees (generic, never exposing internals)
- `internal_message()` — What gets logged (detailed, for debugging)
- Implement `From<T>` for automatic conversions

---

## Structured Logging

**File:** `src-tauri/src/main.rs` (initialization) and commands using it

### Initialize Once
```rust
#[tokio::main]
async fn main() {
    // Initialize tracing on app startup
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_target(false)
        .with_thread_ids(true)
        .init();

    // Now all tracing calls are captured
}
```

### Usage Pattern
```rust
tracing::info!(
    event = "spotify_auth_complete",
    service = "spotify",
    duration_ms = 450,
    status = "success",
);
```

### Log Levels
- `tracing::error!()` — Critical failures (API error, DB down)
- `tracing::warn!()` — Recoverable problems (rate limit hit)
- `tracing::info!()` — Normal events (auth succeeded)
- `tracing::debug!()` — Detailed execution flow (entry/exit logs)

### Why Structured Logging
- **Searchable**: `grep 'event="spotify_auth"'` finds all Spotify auth events
- **Analyzable**: Log aggregation tools can parse structured fields
- **Queryable**: Can filter by status, duration, service
- **Compliance**: Audit trail for security/debugging

---

## RAII Pattern for Logging

**File:** `src-tauri/src/services/logging.rs`

### The Pattern
```rust
pub struct FunctionGuard {
    name: String,
    start: Instant,
}

impl Drop for FunctionGuard {
    fn drop(&mut self) {
        let duration = self.start.elapsed();
        tracing::debug!("← {} ({:?})", self.name, duration);
    }
}
```

### Usage
```rust
pub async fn my_command() -> Result<String, String> {
    let _guard = FunctionGuard::new("my_command");  // Logs entry
    
    // Your logic here
    
    Ok("result".into())
    // Guard dropped here → logs exit with timing
}
```

### Why RAII
- **Automatic**: No need to manually log exit
- **Safe**: Works even if function panics
- **Accurate**: Captures actual execution time including all paths
- **Simple**: One line in your function

### Copy-Paste Template
```rust
// Custom guard for your use case
pub struct MyGuard {
    name: String,
    start: Instant,
}

impl Drop for MyGuard {
    fn drop(&mut self) {
        println!("Cleanup: {}", self.name);
    }
}

// Usage:
{
    let _guard = MyGuard { name: "operation".into(), start: Instant::now() };
    // Do work
}  // Guard dropped here, cleanup runs
```

---

## Rate Limiting Design

**File:** `src-tauri/src/services/rate_limiter.rs`

### The Pattern
```rust
pub struct RateLimiter {
    clients: Arc<Mutex<HashMap<String, ClientLimiter>>>,
    max_tokens: f32,
    refill_rate: f32,
}

impl RateLimiter {
    pub fn allow(&self, client_key: &str) -> bool {
        // Check if bucket has tokens, consume one if so
    }
}
```

### Usage
```rust
let limiter = RateLimiter::new(5.0, 1.0);  // 5 burst, 1 per second

if !limiter.allow("user123") {
    return Err("Rate limit exceeded".into());
}

// Proceed with request
```

### Future: Attribute Macro
```rust
#[rate_limit(max = 5, per_sec = 1)]
pub async fn expensive_function() -> Result<String, String> {
    // Automatically rate-limited
}
```

### Why Token Bucket
- **Burst-friendly**: Allow N requests at once, then throttle
- **Fair**: Each client gets independent bucket
- **Simple**: No complex state tracking
- **Standard**: Used in AWS, Stripe, etc.

---

## Integration Checklist

When adding a new feature, use this checklist:

```
New Endpoint: my_function()

[ ] Create request struct
    pub struct MyRequest {
        pub field: String,
    }

[ ] Implement ValidateInput
    impl ValidateInput for MyRequest {
        fn validate(&self) -> ValidateResult<()> { ... }
    }

[ ] Add error handling
    Err(AppError::ValidationFailed("..."))
    
[ ] Add structured logging
    tracing::info!(event = "my_event", field = "value")

[ ] Add function-level logging
    let _guard = FunctionGuard::new("my_function")

[ ] Add unit tests
    #[test]
    fn test_validation() { ... }

[ ] Document with examples
    /// # Examples
    /// ```
    /// let req = MyRequest { field: "...".into() };
    /// req.validate()?;
    /// ```
```

---

## Learning Progression

**What You've Learned:**

✅ **Phase 1:** Trait-based validation, error types, structured logging  
✅ **Phase 2:** RAII logging pattern, rate limiting design  
⏳ **Phase 3:** Full logging integration (file output, spans)  
⏳ **Phase 4:** Directory structure & scalability  
⏳ **Phase 5:** Generic HTTP client, token refresh patterns  
⏳ **Phase 6:** Documentation & cleanup  

**Where These Patterns Appear:**

| Pattern | This Project | Production Code | Learning Value |
|---------|--------------|-----------------|-----------------|
| Trait validators | ✅ validators.rs | Every API validation | Rust traits |
| Error enums | ✅ errors.rs | Every web framework | Error handling |
| Structured logging | ✅ All commands | Every production app | Debugging |
| RAII drop | ✅ logging.rs | Resource cleanup | Rust ownership |
| Rate limiting | ✅ rate_limiter.rs | Every API | Scaling |

---

## Next: What to Practice

1. **Open another Rust project** and apply these patterns
2. **Try the validator pattern** on a new API endpoint
3. **Write tests** for every validator (example in validators.rs)
4. **Set up file logging** (Phase 3) — configure tracing to write to logs/app.log
5. **Implement file storage** — Use validators/errors for file I/O

---

## Quick Reference

```rust
// Pattern 1: Validate input
req.validate()?;

// Pattern 2: Log structure events
tracing::info!(event = "action", key = value);

// Pattern 3: Automatic entry/exit logging
let _guard = FunctionGuard::new("function_name");

// Pattern 4: Custom errors
Err(AppError::ValidationFailed("reason"))

// Pattern 5: Reusable functions
trait ValidateInput { fn validate(&self) -> ValidateResult<()>; }

// Pattern 6: Rate limiting
if !limiter.allow("client_key") { return Err(...); }
```

---

## Gotchas & Solutions

### Gotcha 1: Validators return ValidateResult, not Result
```rust
// ❌ Wrong
impl ValidateInput for Foo {
    fn validate(&self) -> Result<(), String> { ... }
}

// ✅ Right
impl ValidateInput for Foo {
    fn validate(&self) -> ValidateResult<()> { ... }
}
```

### Gotcha 2: Must call .validate() manually
```rust
// ❌ Wrong: assumes validation happened
pub fn process(req: MyRequest) { ... }

// ✅ Right: validate first
pub fn process(req: MyRequest) -> Result<(), String> {
    req.validate()?;
    ...
}
```

### Gotcha 3: FunctionGuard must be bound
```rust
// ❌ Wrong: guard dropped immediately
FunctionGuard::new("func");  // Exits right away

// ✅ Right: bind to let
let _guard = FunctionGuard::new("func");  // Lives to end of scope
```

### Gotcha 4: Tracing requires initialization
```rust
// ❌ Wrong: Tracing not initialized
tracing::info!("...");  // Silent (does nothing)

// ✅ Right: Initialize in main()
tracing_subscriber::fmt().init();
tracing::info!("...");  // Now captured
```

---

## Further Reading

- Rust error handling: https://doc.rust-lang.org/book/ch09-00-error-handling.html
- Tracing crate: https://docs.rs/tracing/latest/tracing/
- RAII pattern: https://en.wikipedia.org/wiki/Resource_acquisition_is_initialization
- Rate limiting: https://en.wikipedia.org/wiki/Token_bucket
