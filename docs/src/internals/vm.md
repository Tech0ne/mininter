# VM

The VM (`src/runtime/vm.rs`) is a stack-based virtual machine.

## Execution Model

```rust
pub struct Vm {
    stack: Vec<Value>,
    frames: Vec<CallFrame>,
    globals: HashMap<String, Value>,
    self_stack: Vec<Value>,
    string_proto: Rc<RefCell<HashMap<String, Value>>>,
    list_proto: Rc<RefCell<HashMap<String, Value>>>,
    map_proto: Rc<RefCell<HashMap<String, Value>>>,
}
```

The main loop reads opcodes and dispatches:

```rust
loop {
    let op = self.read_op();
    match op {
        Op::Constant(idx) => self.push(chunk.constants[idx].clone()),
        Op::Add => { /* pop two, push sum */ }
        Op::Call(argc) => { /* set up new CallFrame */ }
        // ...
    }
}
```

## Call Frames

Each function call pushes a `CallFrame`:

```rust
struct CallFrame {
    function: Rc<Function>,
    ip: usize,          // instruction pointer
    slot: usize,        // stack base for locals
}
```

`Return` pops the frame and restores the previous function's execution.

## Prototype Lookup

When accessing `obj.field`:

1. Check the object's own entries
2. If it's a map, check `__isa` chain
3. If it's a string/list/map, check the built-in prototype
4. If the found value is callable, wrap it in `BoundMethod`

## Auto-Invocation

`ResolveCall` checks if the top of stack is callable (Function, NativeFunction, BoundMethod). If so, it calls it with 0 arguments. This implements MiniScript's auto-invocation of bare function references.

Use `@func` to suppress this and get the function reference itself.
