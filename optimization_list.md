# Optimization List for Rubik's Cube Solver

## 1. Move Set & Symmetry (The "Low Hanging Fruit")

* **The 18-Move Metric:** Use the Half-Turn Metric (HTM). Include $180^{\circ}$ turns ($U2, D2$, etc.) as single moves to reduce the depth of your tree.
* **Inverse Pruning:** Never allow a move to follow its inverse (e.g., $R$ then $R'$).
* **Redundancy Pruning:** Never allow three turns of the same face in a row (e.g., $R, R, R$ becomes $R'$).
* **Commutative Ordering:** If moving two opposite faces (like $U$ and $D$), always force a specific order (e.g., "U must come before D") to avoid counting $U D$ and $D U$ as different branches.

## 2. Search Efficiency (The "Speed Boosts")

* **Iterative Deepening ($IDA^*$):** Instead of a wide Breadth-First Search, search depth 1, then depth 2, then depth 3. This saves massive amounts of RAM.
* **Meet-in-the-Middle:** Pre-calculate a database of all positions 7–10 moves away from "Solved." If your forward search ever hits a state in that database, you’re done.
* **Transposition Tables:** Use a **Hash Map** to store every state you’ve visited. If you reach the same state again via a different (longer) path, kill that branch immediately.

## 3. Data Representation (The "Memory Savers")

* **Bitboards:** Instead of an array of 54 strings/integers, represent the cube as a series of 64-bit integers. Bitwise operations (shifting bits) are thousands of times faster than array swapping.
* **Coordinate Mapping:** Don't track colors. Track the **Index** (where is the piece?) and **Orientation** (is it flipped?) of the 8 corners and 12 edges separately.
* **Symmetry Reduction:** Treat a cube state and its mirrored/rotated versions as the same "case." This shrinks your search space by a factor of 48.

## 4. Advanced Heuristics (The "God Move")

* **Pruning Tables:** Create a small lookup table that stores the *minimum* moves needed to solve just the corners. If your current cube's corners need 8 moves to solve, but you only have 5 moves left in your search depth, you can mathematically prove that branch is a dead end.
* **Two-Phase Solving (Kociemba):** Don't try to solve the whole cube at once. First, search for a path to the "G1 Subgroup" (where all edges are oriented), then solve the rest from there.
