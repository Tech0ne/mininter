# Defining Functions

```miniscript
// Named function (stored in a variable)
square = function(n)
    return n * n
end function

// No-argument function
sayHi = function
    print "Hi!"
end function

// Multiple parameters
add = function(a, b)
    return a + b
end function
```

## Default Arguments

Missing arguments default to `null`:

```miniscript
greet = function(name)
    if name == null then name = "World"
    print "Hello, " + name + "!"
end function

greet          // Hello, World!
greet("Bob")   // Hello, Bob!
```

## Return Values

`return` exits the function with a value. Without `return`, the function returns `null`.

```miniscript
max = function(a, b)
    if a > b then return a
    return b
end function
```
