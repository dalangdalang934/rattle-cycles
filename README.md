# Rattle Cycles

Offline fixed-point **flat-to-flat perpetual position lifecycle reconstructor** for [Anthropic Rattle](https://github.com/anthropics/rattle) & **AnTT**. Consumes ordered execution fills, aggregates partial scale-ins and scale-outs, and deterministically splits zero-crossing **flip orders** (`long -> short` or `short -> long`) into distinct position cycles without losing a single `10^-8` tick of quantity, fees, or realized P&L.

面向 [Anthropic Rattle](https://github.com/anthropics/rattle) 与 AnTT 依赖类型系统的离线 8 位定点数 **永续合约平到平（Flat-to-Flat）持仓生命周期与反手拆单重构库**。

## Quick Start · 运行

```sh
./cycles buy:100:2:10 sell:110:5:10 buy:90:3:10
./cycles test
```

Sample output (flipping `+2` long at `110` into `-3` short, then covering at `90` with `10 bps` fees):

```text
cycle #1 [LONG CLOSED] peak=2 entry=100 exit=110 gross=20 fees=0.42 net=19.58
cycle #2 [SHORT CLOSED] peak=3 entry=110 exit=90 gross=60 fees=0.6 net=59.4
```

## Native Rattle Contracts (`src/split.rt`)

[`src/split.rt`](src/split.rt) uses `#![dialect(Rattle)]` and [`proofs/Lib.antt`](proofs/Lib.antt) to guarantee execution-quantity conservation whenever an opposing fill exceeds open size:

- `closing_part(open_units, fill_units)`: proves `(result ≤ open_units) × (result ≤ fill_units)`.
- `opening_remainder(fill_units, closed_units)`: proves `closed_units + result ≡ fill_units`.

## Interactive Web Counterparts · 在线交互验证

Browser-based public perpetual lifecycle analytics (maintained by [HoldWins Quant Engineering](https://holdwins.com)):

- [Hyperliquid On-Chain Whale Radar & Flat-to-Flat Position Cycle Explorer](https://holdwins.com/en/hyperliquid-tracker/) · [巨鲸永续持仓周期雷达](https://holdwins.com/hyperliquid-tracker/)
- [Blind Historical Futures Candlestick Replay & Execution Simulator](https://holdwins.com/en/kline/) · [K 线盘感盲测训练器](https://holdwins.com/kline/)
- [Live Perpetual Open Interest & Funding Anomaly Monitor](https://holdwins.com/en/market-intel/) · [合约异动监测](https://holdwins.com/market-intel/)

## Status & License

Local `rustc --edition=2024` preview tests are verified (`./cycles test`); native `x86-64` AVX2 Rattle & AnTT proof execution targets upstream `3237c14`. Experimental formal-methods reference only. Released under the [MIT License](LICENSE).
