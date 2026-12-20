#!/usr/bin/env python3
from pathlib import Path
import re, sys
root = Path(__file__).resolve().parents[1]
errors=[]
for path in (root/'crates/tn-core/src').glob('*.rs'):
    if re.search(r'\b(gpui|gpui_component|gpui_platform)\b', path.read_text()): errors.append(f'{path}: tn-core must remain independent of GPUI')
for path in (root/'templates/starter/src/domain').rglob('*.rs'):
    if re.search(r'\b(gpui|tnengine)\b', path.read_text()): errors.append(f'{path}: domain must remain independent of GPUI')
if errors: print('\n'.join(errors), file=sys.stderr); sys.exit(1)
print('TNEngine architecture checks passed')
