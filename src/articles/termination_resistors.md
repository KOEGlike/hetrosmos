# Termination Resistors

## What do all these words mean???

- `voltage` - think of it like water pressure in a tube, measured in volts
- `current` - think of it like the amount of water flowing through a tube, measured in amps
- `resistance` - this is like an obstruction in a tube which slows down the water, the lower the resistance the higher the current, measured in ohms
- `resistor/load` - an element in a circuit which provides `resistance`
- `electromagnetic waves` - a lot of things fall into the category of EM waves, like light, radio waves, x-rays, etc., but what's most important to us is that electrical signals travel as EM waves
- `transmission line` - a pair of "positive" and "negative" wires, which guide the EM wave/electricity, electricity always travels in loops (this is where circuit some from), and always has a forward and return path 

## Explanation

When electricity starts flowing from a source (like a battery) it doesn't know what is at the other end and how much current to send - if it did this would mean we could communicate faster than light - if we have a resistor with a low value the source has to send more current, and if we have a resistor with a high value it has to send less current.

You may ask: _Then what amount of current does the source send to the wire, if it doesn't know how much to send?_

Well, it just kinda sends the wrong amount, and assumes that the load is equal to the `impedance` (also measured in ohms) of the transmission line. 

`impedance` is a intrinsic property of a transmission line, you can change it for example by varying the spacing between the positive and negative conductors, even a transmission line made from superconductors (a material with no resistance) has `impedance`.

When the EM wave/signal reaches the actual load, it corrects
