
# Accessing VRAM and OAM

To [draw the screen], the PPU must read from [VRAM] (and [CRAM] on GBC) and [OAM] continuously; since only one component can access a given memory area at a time, the CPU becomes unable to access them, or "locked out", during some rendering phases:

- any attempts to write to a locked-out region are ignored (data remains unchanged);
- any attempts to read from a locked-out region will return undefined values (typically \$FF).

Thus, the program should verify that VRAM/CRAM/OAM is accessible before actually accessing it; this can be accomplished using the "mode" bits from [STAT].

:::warning Race condition & interrupts

All of these techniques are inherently vulnerable to [TOCTTOU] bugs: the CPU can only check whether memory is accessible several cycles **before** actually performing the access.

This can be mitigated by relying on [PPU timings] guaranteeing some amount of safe cycles; however, an [interrupt handler] firing during this window would break it!
This can be avoided by disabling interrupts (but that creates many other issues), or by ensuring that interrupts play nice with such access windows.

:::

## VRAM (memory area at $8000-$9FFF) is accessible during Modes 0-2

```
Mode 0 - HBlank Period,
Mode 1 - VBlank Period, and
Mode 2 - Searching OAM Period
```

A typical procedure that waits for accessibility of VRAM would be:

```rgbasm
    ld   hl, $FF41     ; STAT Register
.wait
    bit  1, [hl]       ; Wait until Mode is 0 or 1
    jr   nz, .wait
```

Even if the procedure gets executed at the *end* of Mode 0 or 1, it is
still safe to assume that VRAM can be accessed for a few more cycles
because in either case the following period is Mode 2, which allows
access to VRAM also. However, be careful about STAT interrupts or
other interrupts that could cause the PPU to be back in Mode 3 by the
time it returns. In CGB Mode an alternate method to write data to VRAM
is to use the HDMA Function (FF51-FF55).

If you do not require any STAT interrupts, another way to synchronize to the
start of Mode 0 is to disable all the individual STAT interrupts except Mode 0
(STAT bit 3), enable STAT interrupts (IE bit 1), disable IME (by executing `di`),
and use the `halt` instruction. This allows
use of the entire Mode 0 on one line and Mode 2 on the following line,
which sum to 165 to 288 dots. For comparison, at normal speed (4 dots
per machine cycle), a copy from stack that takes
9 cycles per 2 bytes can push 8 bytes (half a tile) in 144 dots, which
fits within the worst case timing for mode 0+2.

## OAM (memory area at $FE00-$FE9F) is accessible during Modes 0-1

```
Mode 0 - HBlank Period
Mode 1 - VBlank Period
```

During those modes, OAM can be accessed directly or by doing a DMA
transfer (FF46). Outside those modes, DMA out-prioritizes the PPU in
accessing OAM, and the PPU will read $FF from OAM during that time.

A typical procedure that waits for accessibility of OAM would be:

```rgbasm
    ld   hl, $FF41    ; STAT Register
    ; Wait until Mode is -NOT- 0 or 1
.waitNotBlank
    bit  1, [hl]
    jr   z, .waitNotBlank
    ; Wait until Mode 0 or 1 -BEGINS- (but we know that Mode 0 is what will begin)
.waitBlank
    bit  1, [hl]
    jr   nz, .waitBlank
```

The two wait loops ensure that Mode 0 (and Mode 1 if we are at the end
of a frame) will last for a few clock
cycles after completion of the procedure. If we need to wait for the VBlank period, it would be
better to skip the whole procedure, and use a STAT interrupt instead. In any case,
doing a DMA transfer is more efficient than writing to OAM directly.

:::tip LCD off

While the display is disabled, both VRAM and OAM are accessible.
The downside is that the screen is blank (white) during this
period, so disabling the display would be recommended only during
initialization.

:::

[draw the screen]: <#Rendering overview>
[VRAM]: <#VRAM memory map>
[CRAM]: <#LCD Color Palettes (CGB only)>
[OAM]: <#Object Attribute Memory (OAM)>
[STAT]: <#FF41 — STAT: LCD status>
[TOCTTOU]: https://en.wikipedia.org/wiki/Time-of-check_to_time-of-use
[PPU timings]: <#PPU modes>
[interrupt handler]: <#Interrupt handling>
