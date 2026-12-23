# Strings

Strings are immutable sequences of characters, enclosed in double quotes.

```miniscript
greeting = "Hello, World!"
empty = ""
```

## Concatenation

```miniscript
first = "Hello"
last = "World"
print first + ", " + last + "!"  // Hello, World!
```

## Indexing & Slicing

```miniscript
s = "Hello"
print s[0]      // H
print s[-1]     // o
print s[1:3]    // el
```

## String Methods

Strings have methods via the string prototype:

```miniscript
s = "Hello, World!"
print s.len         // 13
print s.upper       // HELLO, WORLD!
print s.lower       // hello, world!
print s.indexOf("World")  // 7
print s.replace("World", "MiniScript")
print s.split(", ")  // ["Hello", "World!"]
```
