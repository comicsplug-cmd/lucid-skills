---
type: principle
---

# Distributed Fallacies

**The network is not reliable, latency is not zero, and bandwidth is not infinite.**

The fallacies of distributed computing are the assumptions applications are written with little error-handling on networking errors: the network is reliable, latency is zero, bandwidth is infinite, the network is secure, topology doesn't change, there is one administrator, transport cost is zero, the network is homogeneous. During a network outage, software written on those assumptions fails as one.

→ Design every network crossing assuming loss, delay and finite bandwidth, and handle the outage the fallacy denied.

Stated by [Failure Modes](../Failure Modes.md).
Sourced from [Wikipedia: Fallacies of Distributed Computing](../Knowledge/Practitioner/wikipedia-fallacies-distributed.md).
