"""Opens a screenshot in sRGB, the colors a web page expects. Screenshots carry
the color profile of the display they were taken on, and WebP pictures made from
their raw values would show, for one, a red that is not the component's.
"""

import io

from PIL import Image, ImageCms


def in_srgb(path):
    shot = Image.open(path)
    profile = shot.info.get("icc_profile")
    shot = shot.convert("RGBA")
    if not profile:
        return shot
    colors = ImageCms.profileToProfile(
        shot.convert("RGB"), ImageCms.ImageCmsProfile(io.BytesIO(profile)), ImageCms.createProfile("sRGB"))
    colors.putalpha(shot.getchannel("A"))
    return colors
