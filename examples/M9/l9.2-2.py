from itertools import product

def sequences(max_length):
    for length in range(max_length + 1):
        yield from product((False, True), repeat=length)

for requests in sequences(4):
    print(requests)
