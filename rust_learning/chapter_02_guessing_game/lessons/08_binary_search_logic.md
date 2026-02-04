# Lesson 8: The Logic of Guessing (Binary Search)

## 🎯 Winning the Strategy

In our guessing game, you receive "Too High" or "Too Low" feedback.

**Bad Strategy (Linear Search):**
1. Is it 1? No.
2. Is it 2? No.
3. Is it 3? No.
...
If the number is 100, you made 100 guesses!

**Winning Strategy (Binary Search):**
Always guess the **middle**.

1. Range 1-100. Guess **50**.
   - "Too High" -> Number is 1-49. (We eliminated 50 numbers!)
2. Range 1-49. Guess **25**.
   - "Too Low" -> Number is 26-49.
3. Range 26-49. Guess **37**.

With this strategy, you can guess a number between 1 and 1,000,000 in just **20 guesses**!

## 🧪 DSA Concept
This is **O(log n)** complexity. Every step cuts the problem size in half.

We will implement the full Binary Search algorithm in code later, but you just implemented the *logic* in your head!
