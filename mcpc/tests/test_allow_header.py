"""Unit tests for the X-MCPC-ALLOW session header handling."""
from types import SimpleNamespace
from xy.ai.mcpc.server.http_transport import apply_allow_header
from xy.ai.mcpc.server.session import Session

def test_allow_header_sets_session_extra_allow():
    calls = []
    session = Session(id='session-id')
    comm_log = SimpleNamespace(log=lambda *args: calls.append(args))
    apply_allow_header(comm_log, session.id, session, ' tests/ , docs/ ')
    assert session.extra_allow == ('tests/', 'docs/')
    assert len(calls) == 1
    assert calls[0][0] == session.id
    assert calls[0][2] == {'event': 'session.allow', 'allow': ['tests/', 'docs/']}

def test_allow_header_without_value_keeps_session_state():
    session = Session(id='session-id')
    session.extra_allow = ('tests/',)
    apply_allow_header(SimpleNamespace(log=lambda *args: None), session.id, session, None)
    assert session.extra_allow == ('tests/',)

def test_allow_header_empty_value_clears_extra_allow():
    session = Session(id='session-id')
    session.extra_allow = ('tests/',)
    apply_allow_header(SimpleNamespace(log=lambda *args: None), session.id, session, '')
    assert session.extra_allow == ()