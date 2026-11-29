# sdl-buttons.awk — renumbers the buttons of muOS's pad mappings for the SDL built into the game (B790).
# muOS's SDL numbers a pad's buttons in plain key-code order, so its mappings (SDL_GAMECONTROLLERCONFIG) count the
# virtual pad's volume keys (114/115) as b0 and b1. The game's SDL (stock SDL3) numbers the keys from BTN_JOYSTICK
# (0x120) up first and the lower ones after, which put every face button two mappings off. This reads the mapping
# lines on stdin and, for each pad in /proc/bus/input/devices with the line's bus, vendor, product and version, writes
# the line back with each bN in SDL3's numbering; other lines unchanged. Busybox awk is enough.
#   awk -f sdl-buttons.awk [-v devices=FILE]   (the launchers run it on muOS only)

function hexval(s,   i, n) {
    n = 0
    s = tolower(s)
    for (i = 1; i <= length(s); i++) n = n * 16 + index("0123456789abcdef", substr(s, i, 1)) - 1
    return n
}

# a little-endian 16-bit field of a mapping's GUID, at character `at`
function le16(guid, at) { return hexval(substr(guid, at + 2, 2) substr(guid, at, 2)) }

# the pad's "B: KEY=" words (64-bit, most significant first) → its key codes, ascending, in `codes` (returns the count)
function keycodes(words, codes,   w, n, j, len, p, d, b, m) {
    n = split(words, w, " ")
    m = 0
    for (j = n; j >= 1; j--) {
        len = length(w[j])
        for (p = 0; p < len; p++) {
            d = index("0123456789abcdef", tolower(substr(w[j], len - p, 1))) - 1
            # bit by bit, halving: muOS's busybox awk has no math support (no ^)
            for (b = 0; b < 4; b++) {
                if (d % 2) codes[m++] = (n - j) * 64 + p * 4 + b
                d = int(d / 2)
            }
        }
    }
    return m
}

# one pad: its key-code-order button k → SDL3's number, in perm[id, k]; a second pad with the same id and other keys
# makes the id ambiguous (left alone)
function addpad(id, words,   codes, m, k, hi, lo, all) {
    if (id == "" || words == "") return
    m = keycodes(words, codes)
    all = ""
    for (k = 0; k < m; k++) all = all " " codes[k]
    if (id in keys) {
        if (keys[id] != all) clash[id] = 1
        return
    }
    keys[id] = all
    hi = 0
    for (k = 0; k < m; k++) if (codes[k] >= 288) hi++
    lo = 0
    for (k = 0; k < m; k++) {
        if (codes[k] >= 288) perm[id, k] = k - lo
        else perm[id, k] = hi + lo++
    }
    count[id] = m
}

BEGIN {
    if (devices == "") devices = "/proc/bus/input/devices"
    id = ""
    words = ""
    while ((getline line < devices) > 0) {
        if (line ~ /^I:/) {
            addpad(id, words)
            words = ""
            split(line, f, /[ =]+/)
            # I: Bus=0019 Vendor=0001 Product=0001 Version=0100
            id = hexval(f[3]) " " hexval(f[5]) " " hexval(f[7]) " " hexval(f[9])
        } else if (line ~ /^B: KEY=/) {
            words = substr(line, 8)
        }
    }
    addpad(id, words)
    close(devices)
}

{
    g = substr($0, 1, index($0, ",") - 1)
    if (length(g) != 32 || g !~ /^[0-9a-fA-F]+$/) { print; next }
    id = le16(g, 1) " " le16(g, 9) " " le16(g, 17) " " le16(g, 25)
    if (!(id in count) || (id in clash)) { print; next }
    n = split($0, f, ",")
    out = f[1]
    for (i = 2; i <= n; i++) {
        c = index(f[i], ":")
        if (i > 2 && c > 0 && substr(f[i], c + 1) ~ /^b[0-9]+$/) {
            k = substr(f[i], c + 2) + 0
            if (k < count[id]) f[i] = substr(f[i], 1, c) "b" perm[id, k]
        }
        out = out "," f[i]
    }
    print out
}
