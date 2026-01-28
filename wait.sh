#!/bin/bash

# Usage: cargo run -- -r 50 'bash wait.sh 0.5' 'bash wait.sh 0.7'

MEAN=${1:-0.5}
VARIANCE=0.005

# Calculate a random float from a normal distribution using Box-Muller transform
runtime=$(awk -v mean=$MEAN -v variance=$VARIANCE -v r=$RANDOM 'BEGIN {
    srand(r);
    u1 = rand();
    u2 = rand();
    # Box-Muller transform
    z0 = sqrt(-2 * log(u1)) * cos(2 * 3.14159265359 * u2);
    val = mean + sqrt(variance) * z0;
    # Ensure positive runtime
    if (val < 0) val = 0;
    print val
}')

echo "Sleeping for $runtime seconds..."
sleep "$runtime"
echo "Done."
