#!/usr/bin/env bash
# script/check_i18n_coverage.sh
# 检查 i18n 翻译覆盖率：代码中的 key 是否都在 YAML 文件中

set -euo pipefail

echo "=== i18n Coverage Check ==="

# 从代码中提取所有 localize("...") 调用的 key
CODE_KEYS=$(grep -rhoE 'localize\("[^"]+"\)' --include='*.rs' crates/ app/ \
    | sed 's/localize("//;s/")//' \
    | sort -u)

# 从 YAML 文件中提取所有 key（支持嵌套）
# 使用 python3 解析 YAML 并展平为 dot notation
EN_KEYS=$(python3 -c "
import yaml, sys

def flatten(d, prefix=''):
    keys = []
    for k, v in d.items():
        full = f'{prefix}.{k}' if prefix else k
        if isinstance(v, dict):
            keys.extend(flatten(v, full))
        else:
            keys.append(full)
    return keys

with open('locales/en.yml') as f:
    data = yaml.safe_load(f)
for key in sorted(flatten(data)):
    print(key)
" 2>/dev/null)

if [ -z "$EN_KEYS" ]; then
    echo "ERROR: Could not parse locales/en.yml"
    exit 1
fi

# 检查代码中有但 YAML 中没有的 key（排除测试 key）
MISSING=0
while IFS= read -r key; do
    # 跳过测试用的 key
    if echo "$key" | grep -q "test"; then
        continue
    fi
    if ! echo "$EN_KEYS" | grep -qx "$key"; then
        echo "  MISSING in YAML: $key"
        MISSING=$((MISSING + 1))
    fi
done <<< "$CODE_KEYS"

if [ $MISSING -gt 0 ]; then
    echo "ERROR: $MISSING keys missing from translation files"
    exit 1
fi

echo "=== i18n Coverage Check Passed ==="
