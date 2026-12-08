import numpy as np
import sympy

vector = []
matrix_rows = []
ids = set()

with open("input") as f:
    for line in f:
        line = line.strip()
        if "between" in line:
            id, _, _, id0, _, id1 = line.split()
            ids.add(id)
            ids.add(id0)
            ids.add(id1)
            matrix_rows.append({
                id: 1,
                id0: -0.5,
                id1: -0.5,
            })
            vector.append([0, 0])
        elif "at" in line:
            id, _, _, c = line.split()
            c = [int(i) for i in c.split(",")]
            ids.add(id)
            matrix_rows.append({id: 1})
            vector.append(c)
        else:
            id, _, d, _, id0 = line.split()
            d = [int(i) for i in d.split(",")]
            ids.add(id)
            ids.add(id0)
            matrix_rows.append({
                id: 1,
                id0: -1,
            })
            vector.append(d)

ids = list(ids)

mat = np.zeros([len(matrix_rows), len(ids)])
vec = np.array(vector)

for r, row in enumerate(matrix_rows):
    for i, j in row.items():
        mat[r][ids.index(i)] = j

print((mat.T @ np.linalg.inv(mat @ mat.T) @ vec)[ids.index("X")])
