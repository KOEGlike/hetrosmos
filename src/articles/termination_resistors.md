# Termination Resistors

_Explaining impedance and how to terminate transmission lines_

## Press Play

There are 4 separate cases, you may notice all of them have reflections, except one...

## Explanation

When electricity starts flowing from a source (like a battery) it doesn't know what is at the other end and how much current to send - if it did this would mean we could communicate faster than light - if we have a resistor as a load with a low resistance the source has to send more current, and if we have a resistor with a high resistance it has to send less current.

You may ask: _Then what amount of current does the source send to the wire, if it doesn't know how much to send?_

Well, it just kinda sends the wrong amount, and assumes that the load is equal to the `impedance` (also measured in ohms) of the transmission line.

`impedance` is an intrinsic property of a transmission line, you can change it for example by varying the spacing between the positive and negative conductors, even a transmission line made from superconductors (a material with no resistance) has `impedance` (all the conductors in these examples are super conductors).

When the EM wave/signal reaches the actual load it corrects its guess, if the load had a higher resistance than the impedance, a positive voltage wave is sent from the load, since the load didn't "need" as much current, and the voltage spikes; and if the load had a lower resistance, a negative voltage wave is sent from the load, and the voltage dips. We call these "corrections" reflections.

But something interesting happens when the load has the same resistance as the impedance of the transmission line: there is no reflection, since the "guess" was correct, the supply sent a current based on the impedance, which actually matched the load. To prevent reflections when a transmission line ends we use `termination resistors` with the same resistance as the impedance of the transmission line, because they stop reflections and terminate a transmission line cleanly.

The 4 cases in the example are:

1. the termination resistor has a higher resistance than the impedance of the transmission line
2. the resistance and the impedance match
3. the resistance is lower than the impedance
4. the resistance and impedance match, but the resistor is in the middle of the transmission line

The only one which doesn't have reflections is case nr. 2

## What do all these words mean???

- `voltage` - think of it like water pressure in a tube, measured in volts
- `current` - think of it like the amount of water flowing through a tube per second, measured in amps
- `resistance` - this is like an obstruction in a tube which slows down the water, the lower the resistance the higher the current, measured in ohms
- `resistor/load` - an element in a circuit which provides `resistance`
- `electromagnetic waves` - a lot of things fall into the category of EM waves, like light, radio waves, x-rays, etc., but what's most important to us is that electrical signals travel as EM waves
- `transmission line` - a pair of "positive" and "negative" wires, which guide the EM wave/electricity, electricity always travels in loops (this is where circuit comes from), and always has a forward and return path
