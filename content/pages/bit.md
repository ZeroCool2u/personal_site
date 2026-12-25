+++
id = "bit"
title = "One bit of memory"
summary = "Two logic gates that remember which switch you pressed last."
updated = "2026-12-25"
order = 2
+++
[THEO: A playable page grown from your old Logic Circuit Simulator. The two sentences here are ours; the circuit, its behaviour and the buttons are computed. Rewrite the sentences or delete the page.] One of my old projects is [an event driven circuit simulator](https://github.com/ZeroCool2u/LogicCircuit). This is the smallest interesting circuit one of those can run: two NOR gates, each listening to the other.

{{live:latch}}

Nothing is stored anywhere. The address of this page is the whole history of the two switches, and the bit is worked out again from that history every time. So an address is a bit, and you can send one to somebody.
