"""Named sample presets. Values are examples for the write-up."""

PRESETS = {
    'ESP': 'ESP for Escape From Tarkov. Mark my3t.',
    'Ammo Notes': 'Escape From Tarkov entry called Ammo Notes. Mark yyhc.',
    'Extract Radar x92': 'Escape From Tarkov entry called Extract Radar x92.',
}


def names():
    return list(PRESETS)


def get(name):
    return PRESETS[name]
# 3nsz-7eac
