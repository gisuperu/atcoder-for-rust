#!/usr/bin/env bash
#
# 競技プログラミング用の cargo プロジェクトを作成するスクリプト
#
# 使い方 (作成後にそのディレクトリへ移動するため source で実行する):
#   source ./new-contest.sh <作成先ディレクトリ>
#
# 例:
#   source .template/new-contest.sh abc468            # リポジトリ直下に abc468 を作成して移動
#   source .template/new-contest.sh practice/abc468   # practice 配下に作成して移動
#
# 処理内容:
#   - <作成先>/Cargo.toml を生成 (proconio を dependencies に追加)
#   - <作成先>/src/bin/ に a.rs 〜 g.rs を template.rs のコピーとして作成
#   - 作成したディレクトリに cd する (source 実行時のみ反映される)

# source 実行かどうかを判定 (zsh / bash 両対応)
NEW_CONTEST_SCRIPT="${BASH_SOURCE[0]:-$0}"
NEW_CONTEST_SOURCED=0
if [ -n "${ZSH_EVAL_CONTEXT:-}" ]; then
    case "$ZSH_EVAL_CONTEXT" in *:file*) NEW_CONTEST_SOURCED=1 ;; esac
elif [ "${BASH_SOURCE[0]:-}" != "$0" ]; then
    NEW_CONTEST_SOURCED=1
fi

_new_contest_main() {
    if [ $# -ne 1 ]; then
        echo "Usage: source $NEW_CONTEST_SCRIPT <作成先ディレクトリ>" >&2
        return 1
    fi

    local target_dir=$1
    local script_dir template_file package_name problem

    script_dir=$(cd "$(dirname "$NEW_CONTEST_SCRIPT")" && pwd) || return 1
    template_file="$script_dir/template.rs"

    if [ ! -f "$template_file" ]; then
        echo "Error: template.rs が見つかりません: $template_file" >&2
        return 1
    fi

    if [ -e "$target_dir" ]; then
        echo "Error: 作成先が既に存在します: $target_dir" >&2
        return 1
    fi

    # パッケージ名は作成先ディレクトリ名から取る
    package_name=$(basename "$target_dir")

    mkdir -p "$target_dir/src/bin" || return 1

    cat > "$target_dir/Cargo.toml" <<EOF || return 1
[package]
name = "$package_name"
version = "0.1.0"
edition = "2024"

[dependencies]
proconio = "0.5.0"
itertools = "0.11.0"
EOF

    for problem in a b c d e f g; do
        cp "$template_file" "$target_dir/src/bin/$problem.rs" || return 1
    done

    echo "Created: $target_dir (a.rs - g.rs)"

    cd "$target_dir" || return 1
    echo "Moved to: $(pwd)"
}

_new_contest_main "$@"
NEW_CONTEST_STATUS=$?
unset -f _new_contest_main

if [ "$NEW_CONTEST_SOURCED" -eq 1 ]; then
    return $NEW_CONTEST_STATUS
else
    if [ $NEW_CONTEST_STATUS -eq 0 ]; then
        echo "Note: 通常実行ではディレクトリ移動が反映されません。移動まで行うには source で実行してください:" >&2
        echo "  source $NEW_CONTEST_SCRIPT <作成先ディレクトリ>" >&2
    fi
    exit $NEW_CONTEST_STATUS
fi
