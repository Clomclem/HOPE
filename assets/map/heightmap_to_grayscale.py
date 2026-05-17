#!/usr/bin/env python3
"""
Heightmap Processor
- Converts a colorized heightmap to grayscale
- Scales it to a target resolution (default 8192x4096)
- Uses high-quality LANCZOS resampling for upscaling

Usage:
    python heightmap_to_grayscale.py input.png output.png
    python heightmap_to_grayscale.py input.png output.png --width 8192 --height 4096
"""

import argparse
from PIL import Image
import sys


def main():
    parser = argparse.ArgumentParser(description="Convert color heightmap to grayscale and resize.")
    parser.add_argument("input", help="Input colorized heightmap image")
    parser.add_argument("output", help="Output grayscale heightmap image")
    parser.add_argument("--width", type=int, default=8192, help="Target width (default: 8192)")
    parser.add_argument("--height", type=int, default=4096, help="Target height (default: 4096)")
    parser.add_argument("--resample", default="LANCZOS", choices=["NEAREST", "BILINEAR", "BICUBIC", "LANCZOS"],
                        help="Resampling filter (default: LANCZOS)")

    args = parser.parse_args()

    try:
        print(f"Loading image: {args.input}")
        img = Image.open(args.input)
        print(f"Original size: {img.size[0]}x{img.size[1]} | Mode: {img.mode}")

        # Convert to grayscale ('L' mode = 8-bit grayscale)
        print("Converting to grayscale...")
        gray_img = img.convert("L")

        # Get resampling filter
        resample_filter = getattr(Image, args.resample, Image.LANCZOS)

        print(f"Resizing to {args.width}x{args.height} using {args.resample}...")
        resized = gray_img.resize((args.width, args.height), resample_filter)

        resized.save(args.output)
        print(f"✓ Saved grayscale heightmap to: {args.output}")
        print(f"Final size: {resized.size[0]}x{resized.size[1]} | Mode: {resized.mode}")

    except Exception as e:
        print(f"Error: {e}", file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()