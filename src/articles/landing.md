# HETEROSMOS: Traveling Electromagnetic Wave Sim

In this lil explorable you'll learn about how electromagnetic waves travel in transmission lines, how they are affected by junctions and what the hell impedance is

## What am I looking at????

The green box is a PCB(Printed Circuit Board), and the transmission lines in our case are pairs of traces (top and bottom) on the PCB

Each junction/node can be one of three things:

- `nothing` - this does not connect the top and bottom trace on the PCB
- `resistor to negative/GND` - this connects the top and bottom part of the junction with a resistor/load
- `source` - this is where our electricity comes from, think of it like a battery

You can drag the nodes around, select them with Ctrl + Left click, connect two selected nodes together, and edit their properties in the left panel

## Press Play!

In this setup the EM wave propagates from the source (red node) and meets some branches, impedance mismatches, and a resistor to GND (black node)

You can see how all these building blocks create a fairly complex system that is pretty hard to understand

## Other examples

You can load up the other examples with their accompanying explanation articles to learn more and understand the individual mechanics of how EM waves work and interact

## Inspiration

<a href="https://youtu.be/2AXv49dDQJw?t=603" target="_blank" rel="noopener noreferrer">This video</a> was the main inspo for this website; it dives even deeper and has a lot clearer explanations of the phenomena described here with much more intuitive analogies.
