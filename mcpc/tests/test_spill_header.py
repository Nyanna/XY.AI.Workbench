"""Unit tests for the X-MCPC-SPILL request header value handling."""
from __future__ import annotations
import pytest
from xy.ai.mcpc.server.http_transport import is_spill_disabled

@pytest.mark.parametrize(('raw', 'expected'), [('off', True), (' OFF ', True), ('on', False), ('', False), (None, False)])
def test_is_spill_disabled(raw, expected):
    assert is_spill_disabled(raw) is expected