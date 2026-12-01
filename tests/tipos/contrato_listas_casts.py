"""3.102.20: overlay explícito; los generadores y fixtures A1 siguen intactos."""
import json
from pathlib import Path
from casos import all_cases as historical_cases, runtime_cases as historical_runtime


def fixture():
    return json.loads(Path(__file__).with_name('listas-casts.json').read_text())


def all_cases():
    f = fixture()
    old = [dict(c, expected_codes=f['historical_overrides'].get(c['id'], c['expected_codes']))
           for c in historical_cases()]
    return old + [dict(c, id='lc_'+c['id']) for c in f['cases']]


def runtime_cases():
    old = [c for c in historical_runtime() if c['id'] not in {
        'lista_heterogenea_valor_real', 'cast_lista_valor_real', 'cast_nominal_valor_real'}]
    return old + [dict(c, id='lc_'+c['id']) for c in fixture()['cases'] if 'expected_stdout' in c]


def rejected_process_cases():
    selected = {'entero_texto','ultimo_elemento','anidadas','default',
                'cast_lista','cast_nominal','cast_generico','cast_default'}
    return [dict(c,id='lc_'+c['id']) for c in fixture()['cases'] if c['id'] in selected]
