# Auto-Invocation & @

In MiniScript, a bare reference to a zero-argument function **automatically calls it**:

```miniscript
sayHi = function
    print "Hi!"
end function

sayHi        // prints "Hi!" — auto-invoked!
```

This is core MiniScript behavior. To get a **reference** to a function without calling it, use `@`:

```miniscript
f = @sayHi   // f is now the function itself, not its result
f             // NOW it calls: prints "Hi!"
```

This is essential for:
- Passing callbacks: `list.sort(@myCompare)`
- Storing function references: `handlers.push(@onEvent)`
- Method references on prototypes

## With Arguments

Functions that require arguments are NOT auto-invoked when called with no parens:

```miniscript
add = function(a, b)
    return a + b
end function

print add(2, 3)   // 5
// add               // would auto-invoke with null args
```
