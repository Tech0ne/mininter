# Maps as Objects

Any map can act as an object by storing functions as values:

```miniscript
dog = {}
dog.name = "Rex"
dog.speak = function
    print self.name + " says Woof!"
end function

dog.speak   // Rex says Woof!
```

When a function is called as a method (via dot notation), `self` refers to the object.
