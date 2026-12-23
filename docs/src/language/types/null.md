# null

`null` represents the absence of a value. Uninitialized variables and missing function arguments default to `null`.

```miniscript
x = null
print x         // null
print typeof(x) // null

greet = function(name)
    if name == null then
        name = "World"
    end if
    print "Hello, " + name + "!"
end function

greet          // Hello, World!
greet("Bob")   // Hello, Bob!
```
