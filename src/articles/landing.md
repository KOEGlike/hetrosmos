# HETROSMOS: Traveling Electromagnetic Wave Sim

In this lil explorable you'll learn about how electromagnetic waves travel in transmission lines, how they are affected by junctions and what the hell impedance is

## What do all these words mean???

- ***electromagnetic waves*** - a lot of things fall into the category of EM waves, like light, radio waves, x-rays, etc., but what's most important to us is that electrical signals travel as EM waves
- ***transmission line*** - a pair of "positive" and "negative" wires, which guide the EM wave/electricity
- ***impedance*** - the load which a wave "sees", before the information about what's at the other end (for example a load) reaches it
- ***junction*** - a point where multiple transmission lines meet

## What am I looking at????

The green box is a PCB(Printed Circuit Board), and the transmission lines in our case are pairs of traces (top and bottom) on the PCB

Each junction/node can be one of three things:

- ***nothing*** - this does not connect the top and bottom trace on the PCB
- ***resistor to negative/GND*** - this connects the top and bottom part of the junction with a resistor/load
- ***source*** - this is where our electricity comes from, think of it like a battery

You can drag the nodes around, select them with Ctrl + Left click, connect two selected nodes together, and edit their properties in the left panel

## Press Play!

When the wave hits the first junction, we can see part of it goes through to the other branches, but part of it gets reflected back. This is because of ***IMPEDANCE MISMATCH***.

Each transmission line has an impedance, which can be varied by changing the conductor spacing and size. Even a lossless transmission line has an impedance.

If two traces have the same impedance, the wave doesn't reflect and just passes through the node. But if there is a mismatch, part of the wave reflects back.

If you have already selected the three traces in this junction, you may have noticed that all three have the same impedance (50 ohms). But then why do the waves reflect back if the impedances are the same? Well, from the wave's point of view, they aren't. The wave comes from a 50 ohm trace, and "sees" two 50 ohm traces up next in parallel, which combine to a 25 ohm impedance, and the wave gets reflected

## Other phenomena

The simulator can also show how termination resistors work, but explaining that is for another time!

If you want to dive deeper, I can highly recommend <a href="https://youtu.be/2AXv49dDQJw?t=603" target="_blank" rel="noopener noreferrer">this video</a>
