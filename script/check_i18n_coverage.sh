#!/usr/bin/env bash
# script/check_i18n_coverage.sh
# 检查 i18n 翻译覆盖率：代码中的 key 是否都在 YAML 文件中

set -euo pipefail

echo "=== i18n Coverage Check ==="

# 从代码中提取所有 localize("...") 调用的 key
CODE_KEYS=$(grep -rhoP 'localize\("([^"]+)"\)' --include='*.rs' crates/ app/ \
    | sed 's/localize("//;s/")//' \
    | sort -u)

# 从 YAML 文件中提取所有 key（简单的二级 key 提取）
# 匹配 "  key:" 格式（两个空格缩进的顶层 key）
EN_KEYS=$(grep -hoP '^\s{2}\w[\w_]*:' locales/en.yml \
    | sed 's/^\s*//;s/:$//' \
    | sort -u)

# 同时提取一级 key（如 "settings:" 下的子 key）
# 匹配 "    key:" 格式（四个空格缩进的二级 key）
EN_KEYS_NESTED=$(grep -hoP '^\s{4}\w[\w_]*:' locales/en.yml \
    | sed 's/^\s*//;s/:$//' \
    | sort -u)

# 合并所有 YAML key
ALL_YAML_KEYS=$(echo -e "$EN_KEYS\n$EN_KEYS_NESTED" | sort -u)

# 检查代码中有但 YAML 中没有的 key
MISSING=0
while IFS= read -r key; do
    # 跳过嵌套 key（如 settings.title 需要匹配 settings.title）
    base_key=$(echo "$key" | cut -d. -f1)
    if ! echo "$ALL_YAML_KEYS" | grep -qx "$key" && \
       ! echo "$ALL_YAML_KEYS" | grep -qx "$base_key"; then
        echo "  MISSING in YAML: $key"
        MISSING=$((MISSING + 1))
    fi
done <<< "$CODE_KEYS"

if [ $MISSING -gt 0 ]; then
    echo "ERROR: $MISSING keys missing from translation files"
    exit 1
fi

echo "=== i18n Coverage Check Passed ==="
