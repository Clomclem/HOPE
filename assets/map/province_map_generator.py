"""
Province Map Generator for Paradox-like Grand Strategy Games

Takes a land/ocean map image and produces a province map with:
- Sharpened land/ocean classification (coastal anti-aliasing cleaned)
- Land split into provinces of customizable average size
- Each province gets a unique, deterministic, visually distinct color
- Fully deterministic (no randomness, fixed processing order)

Usage:
    python province_map_generator.py input.png output.png --target-size 400 --land-threshold 25

Requirements:
    pip install pillow numpy
"""

import argparse
import sys
from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image
import colorsys


def get_province_color(pid: int) -> tuple[int, int, int]:
    """Generate a unique, pleasant color for each province ID using golden ratio hue."""
    if pid < 0:
        return (0, 0, 0)
    # Golden ratio for even hue distribution
    hue = (pid * 0.6180339887498948) % 1.0
    # High saturation and brightness for vibrant map colors
    r, g, b = colorsys.hsv_to_rgb(hue, 0.82, 0.93)
    return (int(r * 255), int(g * 255), int(b * 255))


def main():
    parser = argparse.ArgumentParser(
        description="Generate a province map from a simple land/ocean image for Paradox GSG mods."
    )
    parser.add_argument("input", type=Path, help="Input image path (land ~#e1e1e1, ocean ~#a3d1f0)")
    parser.add_argument("output", type=Path, help="Output province map image path (.png or .bmp recommended)")
    parser.add_argument(
        "--target-size",
        type=int,
        default=380,
        help="Target average land pixels per province (default: 380). Smaller = more provinces.",
    )
    parser.add_argument(
        "--land-threshold",
        type=float,
        default=25.0,
        help="RGB Euclidean distance threshold for sharpening land (default: 25.0). "
             "Lower = stricter land (more ocean), higher = more forgiving land.",
    )
    parser.add_argument(
        "--connectivity",
        type=int,
        default=8,
        choices=[4, 8],
        help="Pixel connectivity when growing provinces (default: 8 for smoother shapes).",
    )
    parser.add_argument(
        "--verbose",
        action="store_true",
        help="Print detailed progress and statistics.",
    )

    args = parser.parse_args()

    if not args.input.exists():
        print(f"Error: Input file not found: {args.input}", file=sys.stderr)
        sys.exit(1)

    print(f"Loading image: {args.input}")
    try:
        img = Image.open(args.input).convert("RGB")
    except Exception as e:
        print(f"Error loading image: {e}", file=sys.stderr)
        sys.exit(1)

    img_array = np.array(img)
    h, w = img_array.shape[:2]
    print(f"Image size: {w}x{h} ({w*h:,} pixels)")

    # === 1. SHARPEN LAND / OCEAN ===
    LAND_COLOR = np.array([0xE1, 0xE1, 0xE1], dtype=float)
    OCEAN_COLOR = np.array([0xA3, 0xD1, 0xF0], dtype=float)

    # Euclidean distance in RGB space
    dist_to_land = np.linalg.norm(img_array.astype(float) - LAND_COLOR, axis=2)

    land_mask = dist_to_land < args.land_threshold

    land_pixels = int(np.sum(land_mask))
    ocean_pixels = w * h - land_pixels
    print(f"After sharpening (threshold={args.land_threshold}):")
    print(f"  Land pixels: {land_pixels:,} ({100*land_pixels/(w*h):.1f}%)")
    print(f"  Ocean pixels: {ocean_pixels:,}")

    if land_pixels == 0:
        print("Error: No land detected after sharpening. Try increasing --land-threshold.", file=sys.stderr)
        sys.exit(1)

    # === 2. SPLIT LAND INTO PROVINCES (deterministic region growing) ===
    print(f"\nSplitting land into provinces (target ~{args.target_size} px each)...")

    province_map = np.full((h, w), -1, dtype=np.int32)
    unassigned = land_mask.copy()

    # 4 or 8 connectivity
    if args.connectivity == 8:
        directions = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]
    else:
        directions = [(-1, 0), (1, 0), (0, -1), (0, 1)]

    province_id = 0
    total_assigned = 0

    while np.any(unassigned):
        # Find the top-left-most unassigned land pixel (deterministic raster order)
        candidates = np.argwhere(unassigned)
        if len(candidates) == 0:
            break
        seed_y, seed_x = candidates[0]

        # Start new province and grow with BFS
        q = deque()
        q.append((seed_y, seed_x))
        unassigned[seed_y, seed_x] = False
        province_map[seed_y, seed_x] = province_id
        current_size = 1

        while q and current_size < args.target_size:
            y, x = q.popleft()
            for dy, dx in directions:
                ny, nx = y + dy, x + dx
                if 0 <= ny < h and 0 <= nx < w and unassigned[ny, nx]:
                    unassigned[ny, nx] = False
                    province_map[ny, nx] = province_id
                    current_size += 1
                    q.append((ny, nx))
                    if current_size >= args.target_size:
                        break
            if current_size >= args.target_size:
                break

        total_assigned += current_size
        province_id += 1

        if args.verbose and province_id % 50 == 0:
            print(f"  Created {province_id} provinces so far...")

    num_provinces = province_id
    avg_size = land_pixels / num_provinces if num_provinces > 0 else 0

    print(f"\nGenerated {num_provinces:,} provinces")
    print(f"Average province size: {avg_size:.1f} pixels")
    print(f"Smallest province: {min(np.bincount(province_map[land_mask]))} pixels")
    print(f"Largest province: {max(np.bincount(province_map[land_mask]))} pixels")

    # === 3. BUILD OUTPUT IMAGE ===
    print("\nAssigning unique colors and saving...")

    output_array = np.full((h, w, 3), OCEAN_COLOR.astype(np.uint8), dtype=np.uint8)

    # Precompute color lookup table (fast)
    max_pid = num_provinces - 1
    color_lut = np.zeros((max_pid + 1, 3), dtype=np.uint8)
    for pid in range(num_provinces):
        color_lut[pid] = get_province_color(pid)

    # Assign land colors
    land_indices = land_mask
    output_array[land_indices] = color_lut[province_map[land_indices]]

    # Create and save image
    out_img = Image.fromarray(output_array, mode="RGB")

    try:
        out_img.save(args.output)
        print(f"\n✓ Saved province map to: {args.output}")
    except Exception as e:
        print(f"Error saving output: {e}", file=sys.stderr)
        sys.exit(1)

    print("\nDone! You can now use this as your provinces.bmp (or convert to .bmp if needed).")
    print("Tip: In Paradox games, you will also need to define province names, history, and adjacencies separately.")


if __name__ == "__main__":
    main()