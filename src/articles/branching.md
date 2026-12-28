# Branching

_What happens when a wave sees a split in the road_

## Press Play

There are two cases in this example, one has reflections and the other doesn't...

## Explanation

In the example with reflections when the wave hits the junction, we can see part of it goes through to the other branches, but part of it gets reflected back. This is because of impedance mismatch.

If you have already selected the three traces in the junction with reflections, you may have noticed that all three have the same impedance (50 ohms). But then why do the waves reflect back if the impedances are the same? Well, from the wave's point of view, they aren't. The wave comes from a 50 ohm trace, and "sees" two 50 ohm traces up next in parallel, which combine to a 25 ohm impedance, and the wave gets reflected.

In the example without reflections, the two upcoming traces are 100 ohms, so when they are combined in parallel they give a 50 ohm impedance, which matches the impedance of the trace which the wave is coming from, resulting in no reflections.

_In the example the transmission lines are terminated with a resistor equal to their impedance, so there are no reflections caused by the open ends_
