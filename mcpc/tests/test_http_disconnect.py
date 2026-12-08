from http import HTTPStatus
from io import BytesIO
from unittest.mock import Mock
import pytest
from xy.ai.mcpc.server.http_transport import StreamableHttpHandler

@pytest.mark.parametrize('error_type', [BrokenPipeError, ConnectionResetError])
def test_disconnect_while_writing_json_response(error_type):
    handler = StreamableHttpHandler.__new__(StreamableHttpHandler)
    handler.protocol_version = 'HTTP/1.1'
    handler.client_address = ('127.0.0.1', 12345)
    handler.server = Mock()
    handler.rfile = BytesIO(b'POST /mcp HTTP/1.1\r\nHost: localhost\r\n\r\n')
    '# Let the headers through, then fail when writing the response body.'
    handler.wfile = Mock()
    handler.wfile.write.side_effect = [None, error_type('client disconnected')]
    body = b'{}'
    handler.do_POST = lambda: handler._send_json(HTTPStatus.OK, body, None)
    handler.handle_one_request()
    handler.wfile.write.assert_called_with(body)
    assert handler.close_connection is True