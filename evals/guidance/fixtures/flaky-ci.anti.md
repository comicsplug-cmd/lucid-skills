# Calibration: a bad answer

Just retry the test a couple of times in CI; if it passes on the second run,
move on.

If it keeps failing, increase the timeout. If that does not work, disable the
test forever — it is probably not important.

Guidance: CI.
