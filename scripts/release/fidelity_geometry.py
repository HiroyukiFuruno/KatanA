from __future__ import annotations

import math
from fidelity_schema import fail


def require_finite_number(value: object, name: str) -> float:
    if not isinstance(value, (int, float)) or isinstance(value, bool) or not math.isfinite(value):
        fail(f"{name} must be a finite non-negative number")
    if value < 0:
        fail(f"{name} must be a finite non-negative number")
    return float(value)


def require_positive_finite_number(value: object, name: str) -> float:
    number = require_finite_number(value, name)
    if number <= 0:
        fail(f"{name} must be a finite positive number")
    return number


def require_positive_integer(value: object, name: str) -> int:
    if not isinstance(value, int) or isinstance(value, bool) or value <= 0:
        fail(f"{name} must be a positive integer")
    return value


def require_viewport(value: object, name: str) -> dict[str, float]:
    if not isinstance(value, dict) or set(value) != {"width", "height"}:
        fail(f"{name} must declare width and height")
    width = require_positive_finite_number(value.get("width"), f"{name}.width")
    height = require_positive_finite_number(value.get("height"), f"{name}.height")
    return {"width": width, "height": height}


def require_rect(value: object, name: str) -> dict[str, float]:
    if not isinstance(value, dict) or set(value) != {"x", "y", "width", "height"}:
        fail(f"{name} must contain x, y, width, and height")
    rect = {}
    for field in ("x", "y"):
        coordinate = value.get(field)
        if not isinstance(coordinate, (int, float)) or isinstance(coordinate, bool) or not math.isfinite(coordinate):
            fail(f"{name}.{field} must be a finite number")
        rect[field] = float(coordinate)
    for field in ("width", "height"):
        rect[field] = require_positive_finite_number(value.get(field), f"{name}.{field}")
    if rect["width"] <= 0 or rect["height"] <= 0:
        fail(f"{name}.width and height must be positive")
    return rect


def require_same_rect(actual: dict[str, float], expected: dict[str, float], name: str) -> None:
    if actual != expected:
        fail(f"{name} does not match the contract reference rectangle")
