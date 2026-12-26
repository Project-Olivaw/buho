"""Turns events of your program into body language of a small desk robot, or of its simulator. Only the standard library.

    from buho import Buho
    Buho("deploy").needs_you()
"""
from .client import Buho, BuhoError
from .drawing import Drawing

__all__ = ["Buho", "BuhoError", "Drawing"]
