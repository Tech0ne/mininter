# Control Flow

MiniScript provides `if`/`else`, `while`, and `for` loops, with explicit `end` delimiters.

The format is as follow:

```miniscript
// simple if
if my_variable == 42 then
    print "my_variable == 42"
end if

// if-else
if my_variable == 42 then
    print "my_variable == 42"
else
    print "my_variable != 42"
end if

// for loop
names = ["alice", "bob", "charlie"]

for name in names
    print "Hi " + name + ", how are you ?"
end for

for i in range(10)
    print "[countdown]: " + i + "..."
end for

// while loop
i = 10
while i > 0
    print "[countdown]: " + i + "..."
    i = i - 1
end while

// guessing game
value = round(rnd * 100)
guess = val(input("guess: "))
while guess != value
    if guess < value then
        print "it's more !"
    else
        print "lower !"
    end if
    guess = val(input("guess: "))
end while
print "you found it !"
```
