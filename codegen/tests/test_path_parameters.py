"""Regression tests for matching path parameter declarations to route placeholders."""
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase
from xy.cgen.config import Config
from xy.cgen.pipeline import run_pipeline
_SCHEMA = "openapi: 3.1.0\ninfo:\n  title: Interactions\n  version: '1'\npaths:\n  /v1/interactions/{id}:\n    delete:\n      operationId: deleteInteraction\n      parameters:\n        - name: PATH_PARAMETER\n          in: path\n          required: true\n          schema: {type: string}\n        - name: interactionsId\n          in: path\n          required: true\n          schema: {type: string}\n        - name: stream\n          in: query\n          schema: {type: boolean}\n      responses:\n        '200':\n          description: The deleted interaction\n          content:\n            application/json:\n              schema: {type: string}\n"

class PathParameterTest(TestCase):

    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        self.config = Config(root / 'openapi.yaml', root / 'out', 'example')

    def generate(self, path_parameter):
        self.config.input_schema.write_text(_SCHEMA.replace('PATH_PARAMETER', path_parameter), encoding='utf-8')
        run_pipeline(self.config)

    def test_unused_path_parameter_is_not_rendered(self):
        self.generate('id')
        package = self.config.output_dir / 'example'
        client, impl, server = ((package / f'{name}.java').read_text(encoding='utf-8')
                                for name in ('V1Client', 'V1ClientImpl', 'V1Server'))
        for source in (client, impl, server):
            self.assertIn('deleteInteraction(String id, Boolean stream)', source)
            self.assertNotIn('interactionsId', source)
        self.assertIn('URLEncoder.encode(String.valueOf(id)', impl)
        self.assertIn('String id = URLDecoder.decode(matcher.group(1)', server)
        self.assertIn('deleteInteraction(id, stream)', server)

    def test_undeclared_placeholder_reports_the_route(self):
        with self.assertRaisesRegex(ValueError, 'DELETE /v1/interactions/\\{id\\}: missing path parameter declarations: id'):
            self.generate('otherId')