import python_binding_rust
import sys
print(sys.executable)
print(sys.prefix)

result = python_binding_rust.suma(1,2)

# print(dir())
print(result)



result = python_binding_rust.count_words("Hola, Hola, Hola yo yo rl")
print(result)
