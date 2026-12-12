---
type: principle
---

# Sampling Rate

**A signal with no frequencies above B hertz is determined by samples spaced less than 1/(2B) seconds apart.**

The Nyquist–Shannon sampling theorem bridges continuous-time and discrete-time signals: sample at more than twice the highest frequency present, and the original signal can be completely determined from its sampled values. Sample slower and the excess frequencies fold back as aliases that no later processing can unfold.

→ Sample at more than twice the highest frequency present, and low-pass filter before sampling, never after.

Stated by [Timing](../Timing.md).
Sourced from [Wikipedia: Nyquist–Shannon Sampling Theorem](../Knowledge/Practitioner/wikipedia-nyquist-shannon.md).
