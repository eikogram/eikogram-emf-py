"""eikogram_emf — EMF (Enhanced Metafile) parsing and byte-faithful serialization.

The compiled extension module lives in ``eikogram_emf.eikogram_emf``; this
package re-exports its public API (``detect_format``, ``parse``, ``serialize``,
``opaque_prefix_len``, the ``Document`` model with typed ``RecordData``, the
resource limits and the ``EmfError`` hierarchy).
"""

from .eikogram_emf import *  # noqa: F403
from . import eikogram_emf

__doc__ = eikogram_emf.__doc__
if hasattr(eikogram_emf, "__all__"):
    __all__ = eikogram_emf.__all__
