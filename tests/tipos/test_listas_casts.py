"""Oráculos del contrato actual, separados de la caracterización histórica A1."""
import unittest
from casos import all_cases as old_cases
from contrato_listas_casts import all_cases, runtime_cases, fixture, rejected_process_cases
from verificar_listas_casts import static_matches, runtime_matches


class ListCastContractTests(unittest.TestCase):
    def test_contract_inventory(self):
        self.assertEqual(len(all_cases()), 217)
        self.assertEqual(len({c['id'] for c in all_cases()}), 217)
        self.assertEqual(len(runtime_cases()), 25)
        self.assertEqual(len(rejected_process_cases()), 8)
        self.assertEqual(len(fixture()['cases']), 48)

    def test_only_six_historical_expectations_change(self):
        old = {c['id']: c for c in old_cases()}
        new = {c['id']: c for c in all_cases() if c['id'] in old}
        changed = {i for i in old if old[i]['expected_codes'] != new[i]['expected_codes']}
        self.assertEqual(changed, set(fixture()['historical_overrides']))
        self.assertEqual(len(changed), 6)
        self.assertTrue(all(old[i]['source'] == new[i]['source'] for i in old))

    def test_scalar_contract_is_unchanged(self):
        old = {c['id']: c for c in old_cases() if c['family'] == 'scalar'}
        self.assertEqual(len(old), 144)
        for c in all_cases():
            if c['id'] in old:
                self.assertEqual(c, old[c['id']])

    def test_rejected_build_needs_diagnostic(self):
        self.assertFalse(static_matches(dict(exit=1, stdout='', stderr='clang missing'), ['E108']))
        self.assertFalse(static_matches(dict(exit=None, error='timeout'), ['E110']))
        self.assertTrue(static_matches(dict(exit=1, stdout='', stderr='E110: elemento incompatible'), ['E110']))

    def test_runtime_contracts_are_positive_and_exact(self):
        for c in runtime_cases():
            self.assertEqual(c['expected_codes'], [])
            self.assertIsInstance(c['expected_stdout'], str)
        self.assertFalse(runtime_matches(dict(exit=0, stdout='texto\n', stderr='E108'), 'texto\n'))

    def test_build_rejections_use_only_supported_contract_codes(self):
        for c in rejected_process_cases():
            self.assertIn(c['expected_codes'], [['E108'], ['E110']])


if __name__ == '__main__':
    unittest.main()
