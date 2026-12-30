# 0002 macOS の検査とビルドを同じジョブで行う

2026-12-30 採用

## 背景と判断

macOS のランナーを Quality と Build で別々に確保していた。実際に [Quality でランナーを確保できなかった回](https://github.com/owayo/hasami/actions/runs/52561416458)と、[Quality が通っても Build が始まらなかった回](https://github.com/owayo/hasami/actions/runs/52562539605)がある。

Ubuntu の Quality が通ったら各 OS の Build を開始する。Apple Silicon の Build では、同じランナーで `make setup`、`make ci`、リリース用のビルドを順に行う。

## 比較した案と影響

macOS の検査を省けば実行時間を短くできるが、OS 固有のテストや lint が抜ける。検査を独立したジョブに残すと、macOS の空き待ちで Linux と Windows のビルドも始められない。

統合後も macOS の空き待ちは起こりうるが、確保は 1 回で済む。ほかの OS のビルドはその待ち時間に進む。macOS で検査が失敗した場合は、そのジョブのビルドを行わず CI は失敗する。

## 見直す条件

ビルドと検査に異なる macOS 環境が必要になった場合や、ジョブ単位の必須チェックを変更する場合は、検査の分け方を見直す。
