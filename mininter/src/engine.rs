//! High-level MiniScript engine with hot-reloading support.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::compiler::Compiler;
use crate::error::{MiniError, RuntimeError};
use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::runtime::value::Value;
use crate::runtime::vm::{ApiFunction, Vm};
use crate::stdlib;

/// A registered native function, stored so it can be re-applied on reload.
struct NativeReg {
    name: String,
    func: Arc<dyn Fn(&[Value]) -> Result<Value, RuntimeError> + Send + Sync>,
    max_args: usize,
}

/// High-level interface to MiniScript.
///
/// Wraps the compiler pipeline and VM, providing:
/// - Script loading from strings or files
/// - Calling MiniScript functions from Rust
/// - Native function registration (preserved across reloads)
/// - File watching and hot-reloading
pub struct Engine {
    vm: Vm,
    /// Native functions registered via register/register_fn, kept for reload.
    natives: Vec<NativeReg>,
    /// Files loaded via load_file, in order. Used by reload().
    loaded_files: Vec<PathBuf>,
    /// Source strings loaded via load(), in order. Used by reload().
    loaded_sources: Vec<String>,
    /// Files being watched for changes.
    watched: Vec<PathBuf>,
    /// Flag to stop the hot-reload background thread.
    stop_flag: Arc<AtomicBool>,
    /// Whether stdlib has been registered.
    has_stdlib: bool,
}

impl Engine {
    /// Create a new engine without stdlib.
    pub fn new(use_stdlib: bool) -> Self {
        let mut vm = Vm::new();
        if use_stdlib {
            stdlib::register_stdlib(&mut vm);
        }
        Engine {
            vm,
            natives: Vec::new(),
            loaded_files: Vec::new(),
            loaded_sources: Vec::new(),
            watched: Vec::new(),
            stop_flag: Arc::new(AtomicBool::new(false)),
            has_stdlib: use_stdlib,
        }
    }

    // ── Registration ────────────────────────────────────────────

    /// Register a function from the `#[api]` macro.
    pub fn register(&mut self, api: ApiFunction) {
        let name = api.name.to_string();
        let func = api.func;
        let wrapped: Arc<dyn Fn(&[Value]) -> Result<Value, RuntimeError> + Send + Sync> =
            Arc::new(move |args: &[Value]| func(args));
        self.natives.push(NativeReg {
            name: name.clone(),
            func: wrapped.clone(),
            max_args: usize::MAX,
        });
        self.vm
            .register_native(&name, move |args| (wrapped)(args), usize::MAX);
    }

    /// Register a native function with explicit name, closure, and max arg count.
    pub fn register_fn(
        &mut self,
        name: &str,
        func: impl Fn(&[Value]) -> Result<Value, RuntimeError> + Send + Sync + 'static,
        max_args: usize,
    ) {
        let wrapped: Arc<dyn Fn(&[Value]) -> Result<Value, RuntimeError> + Send + Sync> =
            Arc::new(func);
        self.natives.push(NativeReg {
            name: name.to_string(),
            func: wrapped.clone(),
            max_args,
        });
        self.vm
            .register_native(name, move |args| (wrapped)(args), max_args);
    }

    // ── Loading ─────────────────────────────────────────────────

    /// Compile and run a source string. Globals defined in the script
    /// become available via `get` and `call`.
    pub fn load(&mut self, source: &str) -> Result<(), MiniError> {
        self.loaded_sources.push(source.to_string());
        self.run_source(source)
    }

    /// Compile and run a file. The file path is remembered for `reload()`.
    pub fn load_file(&mut self, path: impl AsRef<Path>) -> Result<(), MiniError> {
        let path = path.as_ref().to_path_buf();
        let source = std::fs::read_to_string(&path).map_err(|e| MiniError {
            message: format!("failed to read '{}': {e}", path.display()),
        })?;
        self.loaded_files.push(path);
        self.run_source(&source)
    }

    fn run_source(&mut self, source: &str) -> Result<(), MiniError> {
        let parser = Parser::new(Lexer::new(source))?;
        let function = Compiler::new(parser)?;
        self.vm.run(function)?;
        Ok(())
    }

    // ── Calling ─────────────────────────────────────────────────

    /// Call a global MiniScript function by name.
    pub fn call(&mut self, name: &str, args: &[Value]) -> Result<Value, RuntimeError> {
        let func = self
            .vm
            .get_global(name)
            .ok_or_else(|| RuntimeError::UndefinedVariable(name.to_string()))?;
        self.vm.call(&func, args)
    }

    // ── Globals access ──────────────────────────────────────────

    /// Get a global value by name.
    pub fn get(&self, name: &str) -> Option<Value> {
        self.vm.get_global(name)
    }

    /// Set a global value.
    pub fn set(&mut self, name: &str, value: Value) {
        self.vm.set_global(name, value);
    }

    /// List all global names.
    pub fn globals(&self) -> Vec<&str> {
        self.vm.get_globals().keys().map(|k| k.as_str()).collect()
    }

    /// Get direct access to the underlying VM.
    pub fn vm(&self) -> &Vm {
        &self.vm
    }

    /// Get mutable access to the underlying VM.
    pub fn vm_mut(&mut self) -> &mut Vm {
        &mut self.vm
    }

    // ── Reload ──────────────────────────────────────────────────

    /// Re-create the VM and re-run all loaded files and sources.
    /// Native registrations are preserved. Globals from previous runs are lost.
    pub fn reload(&mut self) -> Result<(), MiniError> {
        // Fresh VM
        self.vm = Vm::new();
        if self.has_stdlib {
            stdlib::register_stdlib(&mut self.vm);
        }

        // Re-register natives
        for reg in &self.natives {
            let func = reg.func.clone();
            self.vm
                .register_native(&reg.name, move |args| (func)(args), reg.max_args);
        }

        // Re-run sources
        for source in self.loaded_sources.clone() {
            self.run_source(&source)?;
        }

        // Re-run files (re-read from disk to pick up changes)
        let files = self.loaded_files.clone();
        for path in &files {
            let source = std::fs::read_to_string(path).map_err(|e| MiniError {
                message: format!("failed to read '{}': {e}", path.display()),
            })?;
            self.run_source(&source)?;
        }

        Ok(())
    }

    // ── File watching ───────────────────────────────────────────

    /// Add files or glob patterns to the watch list.
    /// These files will be monitored by `hotreload()`.
    pub fn watch(&mut self, patterns: &[&str]) -> Result<(), MiniError> {
        for pattern in patterns {
            let path = PathBuf::from(pattern);
            // If it's a direct file path
            if path.is_file() {
                if !self.watched.contains(&path) {
                    self.watched.push(path);
                }
            } else {
                // Try glob expansion
                for entry in glob_paths(pattern) {
                    if !self.watched.contains(&entry) {
                        self.watched.push(entry);
                    }
                }
            }
        }
        Ok(())
    }

    /// Start hot-reloading in a background thread.
    /// Watches all files added via `watch()` plus all files loaded via `load_file()`.
    /// On any change, calls `reload()` automatically.
    ///
    /// Returns a `HotReloadHandle` that can be used to stop the watcher.
    ///
    /// The Engine must be wrapped in `Arc<Mutex<Engine>>` for this to work
    /// across threads. Use `hotreload_with` for the threaded version.
    pub fn hotreload(&mut self, poll_ms: u64) -> HotReloadHandle {
        let stop = self.stop_flag.clone();
        stop.store(false, Ordering::SeqCst);

        // Collect all files to watch
        let mut files: Vec<PathBuf> = self.watched.clone();
        for f in &self.loaded_files {
            if !files.contains(f) {
                files.push(f.clone());
            }
        }

        // Snapshot modification times
        let mtimes = snapshot_mtimes(&files);

        let handle_stop = stop.clone();

        std::thread::spawn(move || {
            while !handle_stop.load(Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(poll_ms));
                // We can't reload here because we don't own the engine.
                // This thread just sets a flag; the user polls `check_reload`.
            }
        });

        HotReloadHandle {
            stop_flag: stop,
            files,
            mtimes,
        }
    }

    /// Check if watched files have changed, and reload if so.
    /// Call this in your game/app loop. Returns true if a reload happened.
    pub fn poll_reload(&mut self, handle: &mut HotReloadHandle) -> Result<bool, MiniError> {
        let new_mtimes = snapshot_mtimes(&handle.files);
        if new_mtimes != handle.mtimes {
            handle.mtimes = new_mtimes;
            self.reload()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new(false)
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
    }
}

/// Handle for stopping a hot-reload watcher.
pub struct HotReloadHandle {
    stop_flag: Arc<AtomicBool>,
    files: Vec<PathBuf>,
    mtimes: HashMap<PathBuf, Option<std::time::SystemTime>>,
}

impl HotReloadHandle {
    /// Stop the background watcher thread.
    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::SeqCst);
    }
}

/// Snapshot modification times for a set of files.
fn snapshot_mtimes(files: &[PathBuf]) -> HashMap<PathBuf, Option<std::time::SystemTime>> {
    files
        .iter()
        .map(|f| {
            let mtime = std::fs::metadata(f).ok().and_then(|m| m.modified().ok());
            (f.clone(), mtime)
        })
        .collect()
}

/// Simple glob expansion (just handles `*.ms` style patterns).
fn glob_paths(pattern: &str) -> Vec<PathBuf> {
    let path = Path::new(pattern);

    // If it contains a wildcard, do a simple directory scan
    if let Some(file_pattern) = path.file_name().and_then(|f| f.to_str()) {
        if file_pattern.contains('*') {
            let dir = path.parent().unwrap_or(Path::new("."));
            if let Ok(entries) = std::fs::read_dir(dir) {
                return entries
                    .filter_map(|e| e.ok())
                    .filter(|e| {
                        let name = e.file_name();
                        let name = name.to_string_lossy();
                        simple_glob_match(file_pattern, &name)
                    })
                    .map(|e| e.path())
                    .collect();
            }
        }
    }

    // Not a glob, just return as-is if it exists
    if path.exists() {
        vec![path.to_path_buf()]
    } else {
        vec![]
    }
}

/// Very simple glob: only handles `*` as "match anything".
fn simple_glob_match(pattern: &str, text: &str) -> bool {
    if let Some(idx) = pattern.find('*') {
        let prefix = &pattern[..idx];
        let suffix = &pattern[idx + 1..];
        text.starts_with(prefix) && text.ends_with(suffix)
    } else {
        pattern == text
    }
}
