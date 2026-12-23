"""C107 part 2d: from a calculated coefficient to its limits, with the measured error of the ascent formula (ruling 74, section 2).

The limits of the two ends of the crossflow drag are kept apart: a value calculated with the low end is divided by the ratios of the low
end only, and so for the high end. A ratio is calculated / measured, a shift is calculated - measured in body lengths, so
true = calculated / ratio and true = calculated - shift. The formula did not pass its stop rule; the limits come from the measurements.
"""
import c107_ascent as ascent
import c107_ascent_formula as formula
from c107_compare import RATIO_STEP, SHIFT_STEP, outward

SMALL_ANGLE = 5.0      # deg: below it the range at zero angle counts as well
ZERO_OFFSET = 0.06     # absolute error of C_N: size of the zero offset of the tunnels, listed apart (rulings 70 and 74)
OFFSET_ALPHA = 0.05    # deg: the two readings of set W this close to zero have no meaning as a ratio (ruling 74, section 1a)
OFFSET_SET = 'W'
POINTWISE = {'CN': ('CN', 'CN slope'), 'CP': ('CP', 'CP slope'), 'wing CN': ('wing CN', 'wing CN slope')}


def is_offset(r):
    return r['set'] == OFFSET_SET and r['item'] == 'CN' and abs(r['alpha']) < OFFSET_ALPHA


def has_cylinder(shape):
    """Only sets AA, AD and M hold bodies without one; their names end in the length of the cylinder."""
    return not (shape.split()[0] in ('AA', 'AD') and shape.endswith('+0'))


def outer(rows, item, band):
    """(limits rounded outward, the readings behind them) of one item, end and segment, or None."""
    chosen = [r for r in rows if r['kept'] and r['item'] == item and ascent.within(r['mach'], band) and not is_offset(r)]
    if item.startswith('wing') and band == ascent.HIGH_SEGMENT:
        chosen += [r for r in rows if r['kept'] and r['item'] == item and r['set'] != ascent.SEEN and r['mach'] == ascent.LAST_WING_MACH]
    if not chosen:
        return None
    shift = item in ascent.SHIFTS
    neutral, step = (0.0, SHIFT_STEP) if shift else (1.0, RATIO_STEP)
    return outward(min(r['result'] for r in chosen), max(r['result'] for r in chosen), neutral, step), ascent.edges(chosen, True, shift)


def limits_table(rows_by_end, blunt, cylinders_only=False):
    """{end: {item: {segment: {limits, set by, before the round nose}}}}. `blunt`: change by a round nose, applied to the zero-angle items."""
    out = {}
    for end, rows in rows_by_end.items():
        rows = [r for r in rows if has_cylinder(r['shape'])] if cylinders_only else rows
        out[end] = {}
        for item in (i for pair in POINTWISE.values() for i in pair):
            for band in ascent.SEGMENTS:
                found = outer(rows, item, band)
                if not found:
                    continue
                limits, by = found
                change = (blunt or {}).get(f'{ascent.SLOPE_ITEMS.get(item)} {band[0]}-{band[1]}')
                wider = ascent.blunter(limits, change, item in ascent.SHIFTS) if change else limits
                out[end].setdefault(item, {})[band] = {'limits': wider, 'without the round nose': limits, 'set by': by}
    return out


def at(table, end, kind, mach, alpha):
    """Outermost limits that count at this Mach number and angle, and what sets each: both segments at their boundary, both the pointwise
    and the zero-angle range below 5 deg. `kind`: CN, CP or wing CN."""
    pointwise, zero = POINTWISE[kind]
    items = [zero] if alpha == 0.0 and kind != 'wing CN' else [pointwise, zero] if abs(alpha) < SMALL_ANGLE else [pointwise]
    found = [(item, band, v) for item in items for band, v in table[end].get(item, {}).items() if ascent.within(mach, band)]
    if not found:
        raise ValueError(f'no measured range for {kind} at Mach {mach}, {alpha} deg')
    low, high = min(found, key=lambda f: f[2]['limits'][0]), max(found, key=lambda f: f[2]['limits'][1])

    def named(f, k):
        rounded = f[2]['limits'][k] != f[2]['without the round nose'][k]
        by = f[2]['set by'][('low', 'high')[k]]
        text = by if isinstance(by, str) else f"{by['shape']}, Mach {by['mach']:g}, {by['alpha']:g} deg" + (' (cone of 30 to 40 deg)' if 'flag' in by else '')
        return f"{f[0]} {f[1][0]}-{f[1][1]}: {text}" + (', widened for the round nose' if rounded else '')
    return low[2]['limits'][0], high[2]['limits'][1], named(low, 0), named(high, 1)


def coefficient(value, ratios, offset=0.0):
    """(lower, upper) of a coefficient calculated as `value`; the ratios are swapped by the division, the sign by a negative value."""
    ends = sorted((value / ratios[0], value / ratios[1]))
    return ends[0] - offset, ends[1] + offset


def centre(x, shifts):
    """(foremost, rearmost) centre, same unit as the shifts."""
    return x - shifts[1], x - shifts[0]


ENDS = formula.ENDS
