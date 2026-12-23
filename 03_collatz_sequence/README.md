# Exercise: Collatz Sequence

The Collatz Sequence is defined as follows, for an arbitrary n1 greater than zero:

If $n_i$ is 1, then the sequence terminates at $n_i$.
If $n_i$ is even, then $n_{i+1} = n_i / 2$.
If $n_i$ is odd, then $n_{i+1} = 3 * n_i + 1$.

For example, beginning with $n_1 = 3$:

1. 3 is odd, so $n_2 = 3 * 3 + 1$;
1. 10 is even, so $n_3 = 10 / 2 = 5$;
1. 5 is odd, so $n_4 = 3 * 5 + 1 = 16$;
1. 16 is even, so $n_5 = 16 / 2 = 8$;
1. 8 is even, so $n_6 = 8 / 2 = 4$;
1. 4 is even, so $n_7 = 4 / 2 = 2$;
1. 2 is even, so $n_8 = 1$; and
1. the sequence terminates.

Write a function to calculate the length of the Collatz sequence for a given initial $n$.
