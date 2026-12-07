import pprint

data = "sample.txt"

forest = []
with open(data) as f:
    for line in f.readlines():
        plot = []
        line = line.strip()
        for char in line:
            plot.append(char)
        forest.append(plot)
# pprint.pp(forest)

# n x n matrix so this is ok
n = len(forest[0])

def is_square(pos, dist):
    i, j = pos
    try:
        return (
            forest[i][j] == "#" and 
            forest[i][j + dist] == "#" and 
            forest[i + dist][j] == "#" and 
            forest[i + dist][j + dist] == "#")
    except:
        return False
    
# Will have to do this one later Not sure how to check for rotated squares
def is_rotated_square(pos, dist):
        
    pass
    
i = 0
squares = 0
while i < n:
    j = 0 
    while j < n:
        pos = (i, j,)
        # print(pos)
        for k in range(1, n):
           if is_square(pos, k):
               squares += 1 
        j += 1
    i += 1
print(squares)
    