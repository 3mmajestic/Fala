"""Check the real Windows icon resources after the PyInstaller build."""
from pathlib import Path
from struct import unpack_from

import pefile


def check_icon():
    icon = Path("assets/Fala.ico").read_bytes()
    count = unpack_from("<H", icon, 4)[0]
    expected = {}
    for index in range(count):
        width, _, length, offset = unpack_from("<BB6xII", icon, 6 + 16 * index)
        expected[width or 256] = icon[offset:offset + length]

    with pefile.PE("dist/Fala.exe", fast_load=True) as exe:
        exe.parse_data_directories(directories=[pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_RESOURCE"]])
        resources = {group.id: group.directory for group in exe.DIRECTORY_ENTRY_RESOURCE.entries}
        icons = resources[pefile.RESOURCE_TYPE["RT_ICON"]].entries
        group = resources[pefile.RESOURCE_TYPE["RT_GROUP_ICON"]].entries[0]
        record = group.directory.entries[0].data.struct
        table = exe.get_data(record.OffsetToData, record.Size)
        embedded = {}
        for index in range(unpack_from("<H", table, 4)[0]):
            width, image_id = unpack_from("<B11xH", table, 6 + index * 14)
            image = next(entry for entry in icons if entry.id == image_id)
            record = image.directory.entries[0].data.struct
            embedded[width or 256] = exe.get_data(record.OffsetToData, record.Size)

    if embedded != expected or not {16, 32, 48, 256}.issubset(embedded):
        raise SystemExit("Fala.exe icon does not match assets/Fala.ico")
    print("Verified icon in Fala.exe at sizes", sorted(embedded))


if __name__ == "__main__":
    check_icon()
