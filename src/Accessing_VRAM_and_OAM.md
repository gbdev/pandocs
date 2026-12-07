# Accessing video memory

When the PPU is [drawing the screen](<#Rendering overview>), it is often directly reading from Video Memory (VRAM) and from the Object Attribute Memory (OAM).
During these periods, the Game Boy CPU cannot access VRAM and OAM.

That means that any attempts to write to VRAM or OAM are ignored (data remains unchanged).
And any attempts to read from VRAM or OAM will return undefined data (typically $FF).

For this reason the program should verify if VRAM/OAM is accessible before actually reading or writing to it.
This is usually done by reading the Mode bits from [the STAT Register](<#FF41 — STAT: LCD status>).
When doing this (as described in the examples below) you should take care that **no interrupts occur between the wait loops and the following memory access**;
the memory is guaranteed to be accessible only for a few cycles (less than Mode 2's length) just after a wait loop exits.

:::important Memory access timing

Keep in mind that all `ld`[^stack_timing] instructions access memory during their last cycle.

:::

The simplest solution is to [turn the LCD off], since that turns the PPU off also, and thus the CPU no longer competes to access video memory.
However, this has a few different drawbacks:

- The screen is blanked (using a whiter-than-white colour) while the LCD is off *and for the entire first frame* after turning it back on.
  In particular, this will cause a white flash if the screen has been faded to white.
- LCD-bound interrupts ([VBlank](<#INT $40 — VBlank interrupt>) and [STAT](<#INT $48 — STAT interrupt>)) will not trigger while the LCD is off; in particular, if tying music playback to the VBlank interrupt (which is desirable for several reasons) then music will skip unless this is somehow manually accounted for.

## Accessing VRAM or GBC palettes

:::tip

In GBC Mode, consider using [VRAM DMA]!

:::

These are only locked during Mode 3 (Rendering).
Note that [monochrome palettes] are not affected and *can* be modified even in the middle of rendering; [*Prehistorik Man* uses this](https://eldred.fr/blog/prehistorik/#intro-text) to draw the scrolling text before its title screen.

Note that many games limit themselves to accessing those only during VBlank, but this is very wasteful:

Best case | Worst case
----------|------------
<svg viewBox="0 0 456 154"><rect x=0 y=0 width=80 height=144 fill="#ffd966"/><rect x=80 y=0 width=172 height=144 fill="#ff8000"/><rect x=252 y=0 width=204 height=144 fill="#97d077"/><rect x=0 y=144 width=456 height=10 fill="#00ffff"/></svg> HBlank (green) totals 29376 dots = **7344** single-speed M-cycles | <svg viewBox="0 0 456 154"><rect x=0 y=0 width=80 height=144 fill="#ffd966"/><rect x=80 y=0 width=289 height=144 fill="#ff8000"/><rect x=369 y=0 width=87 height=144 fill="#97d077"/><rect x=0 y=144 width=456 height=10 fill="#00ffff"/></svg> HBlank (green) totals 12528 dots = **3132** single-speed M-cycles

By comparison, VBlank (cyan) is always 4560 dots = **1140** single-speed M-cycles.
Note also that the worst case would require 10 [OBJs] + Window on *each* scanline, which is highly unrealistic; in practice, HBlank infrequently falls below 20000 dots = **5000** single-speed M-cycles per frame.
Also, keep in mind that OAM scan (yellow) provides an additional 11520 dots = **2880** single-speed M-cycles per frame on top of HBlank!

Since both VBlank and HBlank are followed by OAM scan, we can check whether we are *currently* in either blanking period, and in the worst case we happen to check its very last cycle and immediately enter the 20-cycle OAM scan.

Since HBlank is mode `%00` and VBlank is mode `%01`, checking the upper bit of the `STAT` mode matches both at the same time:

```rgbasm
.waitBlank
    ldh a, [rSTAT] ; $FF41
    and STAT_BUSY ; %0000_0010
    jr nz, .waitBlank ; If we didn't witness either blanking mode, try again.
```

...in the worst case, `STAT` is read on the last cycle of either, and thus the first four M-cycles of OAM scan are consumed by the `and` and (untaken) `jr`, leaving **16** M-cycles (**36** in double-speed mode) to safely access VRAM / CRAM.

:::tip Alternative

It is possible, although rarer, to use a `hl`-based loop instead:

```rgbasm
    ld hl, rSTAT
.waitBlank
    bit B_STAT_BUSY, [hl] ; bit 1, [hl]
    jr nz, .waitBlank
```

This loop is tighter (**18** safe M-cycles, **38** in double-speed mode), but it is uncommon for `hl` not to be used right after, and `pop hl` would waste 3 cycles and fall below the `a`-based loop.

:::

### Nitrocopy

A "Nitrocopy" (named after its inventor, nitro2k01) inverts the "knock before entering" paradigm into "try until witnessing success".
It boils down to code like this:

```rgbasm
.retry
    ld [hl], a ; Attempt to write...
    cp [hl] ; ...check if it has gone through...
    jr nz, .retry ; ...and keep trying if we can't confirm.
```

While this method is simpler and more reliable (it works regardless of interrupts), it also has several caveats:

- Each failed attempt triggers one or two false-positive "attempt to access VRAM has been blocked" warnings in debugging emulators, greatly diminishing their usefulness.
- Writing to OAM while it's locked triggers [OAM corruption], so this should not be used to write to OAM on vulnerable consoles.
- This only works because the write operation is idempotent, so this cannot be used to write to [`BGPD`/`OBPD`] when address auto-increment is enabled.
- Since locked reads return \$FF, this cannot be used to reliably write the byte \$FF.
- This only works for a single write, whereas a "locking" loop can usually fit around three writes.

## Accessing OAM (\$FExx)

:::tip

Consider using [OAM DMA]!
It copies all of OAM faster than the CPU can (even with the overhead of jumping to HRAM and returning).

Keep in mind, however, that starting an OAM DMA mid-scanline can cause visual issues due to making the PPU read \$FF.

:::

Unlike the others, OAM *is* locked during OAM scan, thus a different strategy is required.
The recommended way is to try syncing instead with the *start* of a blanking period (though VBlank duties are generally better left to the VBlank [interrupt handler]):

```rgbasm
    ld hl, rSTAT ; $FF41
.waitNotBlank
    bit B_STAT_BUSY, [hl]
    jr z, .waitNotBlank
.waitBlank
    bit B_STAT_BUSY, [hl]
    jr nz, .waitBlank
    ; We are up to 6 cycles into HBlank here.
```

:::note Affected address range

The entire \$FExx memory range is locked like this, which also affects the [unusable memory range] just past OAM even though the PPU does not access it.

:::

## Syncing to the LCD

If you do not require any STAT interrupts, another way to synchronize to the
start of Mode 0 is to disable all the individual STAT interrupts except Mode 0
(STAT bit 3), enable STAT interrupts (IE bit 1), disable IME (by executing `di`),
and use the `halt` instruction. This allows
use of the entire Mode 0 on one line and Mode 2 on the following line,
which sum to 165 to 288 dots. For comparison, at normal speed (4 dots
per machine cycle), a copy from stack that takes
9 cycles per 2 bytes can push 8 bytes (half a tile) in 144 dots, which
fits within the worst case timing for mode 0+2.

[^stack_timing]: `push` and `pop`'s memory access timings are more complicated, in part because they also access memory on different dots within their M-cycles.

[monochrome palettes]: <#LCD Monochrome Palettes>
[OBJs]: <#Object Attribute Memory (OAM)>
[turn the LCD off]: <#LCDC.7 — LCD enable>
[VRAM DMA]: <#DMA Transfers to VRAM>
[OAM corruption]: <#OAM Corruption Bug>
[OAM DMA]: <#OAM DMA Transfer>
[interrupt handler]: <#Interrupt handling>
[`BGPD`/`OBPD`]: <#LCD Color Palettes (CGB only)>
[unusable memory range]: <#FEA0–FEFF range>
