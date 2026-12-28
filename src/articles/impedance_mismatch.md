# Impedance Mismatch

_You should read the `Termination Resistor` example's article before reading this one_

## Press Play

There are two cases in this example, one has reflections and the other doesn't...

## Explanation

Each one of the cases has two traces. In the one without reflections both traces have the same impedance of 50 ohms, while in the one with reflections the trace which is connected to the source has an impedance of 50 ohms, and the one which is connected to the termination resistor has an impedance of 100 ohms.

The impedance change has the same effect on the reflected EM wave as a termination resistor with a different value than the impedance of the transmission line, but the rest of the wave continues to the next trace. If the impedance of the upcoming transmission line is higher than the one which the wave is coming from, a "positive voltage wave" is sent to the source, if it's lower then a "negative voltage wave" is sent.

_In the example the transmission lines are terminated with a resistor equal to their impedance, so there are no reflections caused by the open ends_
