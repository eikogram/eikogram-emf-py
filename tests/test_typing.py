"""PEP 561 type information: the stub and py.typed marker ship with the package."""

from __future__ import annotations

import importlib.resources
import re

import eikogram_emf


def test_package_ships_pep561_type_information():
    package = importlib.resources.files("eikogram_emf")
    assert (package / "py.typed").is_file()
    stub = (package / "__init__.pyi").read_text(encoding="utf-8")
    assert "__version__: str" in stub
    for name in eikogram_emf.__all__:
        if name == "__version__":
            continue
        if name[0].isupper():
            assert re.search(rf"^class {name}\b", stub, re.M), f"{name} missing from the stub"
        else:
            assert re.search(rf"^def {name}\b", stub, re.M), f"{name} missing from the stub"


def test_module_docstring_is_set():
    assert eikogram_emf.__doc__ is not None
    assert "eikogram" in eikogram_emf.__doc__
