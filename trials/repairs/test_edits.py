import unittest

from edits import apply


class EditTests(unittest.TestCase):
    def test_equivalent_answers(self):
        edit = '["payments.py","down","nearest"]'
        for answer in (edit, f'[{edit}]', f'Fixed rounding.\n```json\n[{edit}]\n```'):
            self.assertEqual(apply({'payments.py': 'down'}, answer), {'payments.py': 'nearest'})
        self.assertEqual(apply({'a': 'b'}, '[]'), {'a': 'b'})

    def test_no_guessing_or_partial_writes(self):
        original = {'a': 'one two two'}
        for text in ('', '["a","one",', '["other","one","x"]', '["a","two","x"]',
                     '```json\n[]\n```\n```json\n[]\n```', '[["a","one","x"], ["a","missing","y"]]'):
            with self.assertRaises(ValueError):
                apply(original, text)
            self.assertEqual(original, {'a': 'one two two'})
