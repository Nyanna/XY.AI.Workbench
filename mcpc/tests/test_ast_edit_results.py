import pytest
from xy.ai.mcpc.tools.ast.edit_block import EditBlockBatchResult, EditBlockResult
from xy.ai.mcpc.tools.ast.edit_marks import EditMarksBatchResult, EditMarksResult
from xy.ai.mcpc.tools.ast.outcomes import NodeError
from xy.ai.mcpc.tools.ast.replace import ReplaceBatchResult, ReplaceResult

@pytest.mark.parametrize('batch_type, result_type', [(EditBlockBatchResult, EditBlockResult), (EditMarksBatchResult, EditMarksResult), (ReplaceBatchResult, ReplaceResult)])
def test_ast_edit_batch_compacts_adjacent_plain_results(batch_type, result_type):
    path = '/src/hosting.rs'
    other = '/src/other.rs'
    batch = batch_type(
        results=[
            result_type(
                path=path, id='a', new_id='a'), result_type(
                    path=path, id='b', new_id='b'), result_type(
                        path=path, id='a', new_id='a'), result_type(
                            path=path, id='c', new_id='renamed'), result_type(
                                path=path, id='d', new_id='d', warnings=(
                                    'check this',)), result_type(
                                        path=other, id='e', new_id='e'), result_type(
                                            path=path, id='f', new_id='f'), result_type(
                                                path=path, id='f', new_id='f'), result_type(
                                                    path=path, id=None, new_id='g')], errors=[
                                                        NodeError(
                                                            path=path, id='failed', error='not found')])
    assert batch.to_dict() == {
        'results': [
            {
                'path': path, 'ids': [
                    'a', 'b']}, {
                        'path': path, 'id': 'c', 'new_id': 'renamed'}, {
                            'path': path, 'id': 'd', 'warnings': ['check this']}, {
                                'path': other, 'id': 'e'}, {
                                    'path': path, 'id': 'f'}, {
                                        'path': path, 'new_id': 'g'}], 'errors': [
                                            {
                                                'path': path, 'id': 'failed', 'error': 'not found'}]}