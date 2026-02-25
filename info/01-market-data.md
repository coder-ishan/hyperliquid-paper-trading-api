# 1. MARKET DATA ENDPOINTS

## Overview
Market data endpoints provide real-time pricing, order book, trade history, and candlestick data.

---

## 1.1 `allMids`
**Description:** Retrieves mid prices for all coins. Falls back to last trade price if order book is empty.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"allMids"` | Yes |
| `dex` | `string` | No |

**Response:** `Record<string, string>` — map of coin name to price string.

**Example Request:**
```json
{
  "type": "allMids"
}
```

**Example Response:**
```json
{
  "BTC": "42500.50",
  "ETH": "2350.75",
  "SOL": "180.25"
}
```

---

## 1.2 `l2Book`
**Description:** Level 2 order book snapshot (max 20 levels per side).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"l2Book"` | Yes |
| `coin` | `string` | Yes |
| `nSigFigs` | `number` | No |
| `mantissa` | `number` | No |

**Response Struct:**
```typescript
{
  coin: string,
  time: number,
  levels: [
    Array<{ px: string, sz: string, n: number }>,  // bids
    Array<{ px: string, sz: string, n: number }>   // asks
  ]
}
```

**Example Request:**
```json
{
  "type": "l2Book",
  "coin": "BTC"
}
```

**Example Response:**
```json
{
  "coin": "BTC",
  "time": 1708123456789,
  "levels": [
    [
      { "px": "42500.00", "sz": "1.5", "n": 3 },
      { "px": "42499.50", "sz": "2.0", "n": 5 }
    ],
    [
      { "px": "42501.00", "sz": "1.2", "n": 2 },
      { "px": "42501.50", "sz": "3.0", "n": 4 }
    ]
  ]
}
```

---

## 1.3 `recentTrades`
**Description:** Most recent public trades for a specific asset.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"recentTrades"` | Yes |
| `coin` | `string` | Yes |

**Response Struct:**
```typescript
Array<{
  coin: string,
  side: string,
  px: string,
  sz: string,
  hash: string,
  time: number,
  tid: number
}>
```

**Example Request:**
```json
{
  "type": "recentTrades",
  "coin": "ETH"
}
```

**Example Response:**
```json
[
  {
    "coin": "ETH",
    "side": "B",
    "px": "2350.50",
    "sz": "5.0",
    "hash": "0x123abc...",
    "time": 1708123450000,
    "tid": 42
  },
  {
    "coin": "ETH",
    "side": "A",
    "px": "2350.75",
    "sz": "3.5",
    "hash": "0x456def...",
    "time": 1708123449000,
    "tid": 41
  }
]
```

---

## 1.4 `candleSnapshot`
**Description:** Historical OHLCV candlestick data (max 5000 candles).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"candleSnapshot"` | Yes |
| `req.coin` | `string` | Yes |
| `req.interval` | `string` | Yes |
| `req.startTime` | `number` (ms) | Yes |
| `req.endTime` | `number` (ms) | No |

**Supported Intervals:** `1m`, `5m`, `15m`, `1h`, `4h`, `1d`

**Response Struct:**
```typescript
Array<{
  T: number,    // close time
  c: string,    // close
  h: string,    // high
  i: string,    // interval
  l: string,    // low
  n: number,    // trade count
  o: string,    // open
  s: string,    // coin symbol
  t: number,    // open time
  v: string     // volume
}>
```

**Example Request:**
```json
{
  "type": "candleSnapshot",
  "req": {
    "coin": "BTC",
    "interval": "1h",
    "startTime": 1708100000000,
    "endTime": 1708200000000
  }
}
```

**Example Response:**
```json
[
  {
    "T": 1708103600000,
    "c": "42500.50",
    "h": "42600.00",
    "i": "1h",
    "l": "42400.00",
    "n": 256,
    "o": "42450.00",
    "s": "BTC",
    "t": 1708100000000,
    "v": "150.5"
  }
]
```

---

## 1.5 `maxMarketOrderNtls`
**Description:** Maximum notional values/sizes for market orders per asset.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"maxMarketOrderNtls"` | Yes |

**Response:** Array of max notional objects per asset.

**Example Request:**
```json
{
  "type": "maxMarketOrderNtls"
}
```

**Example Response:**
```json
[
  {
    "coin": "BTC",
    "maxMarketOrderNtl": "10000000.00"
  },
  {
    "coin": "ETH",
    "maxMarketOrderNtl": "5000000.00"
  }
]
```

---

## Usage Notes

- **Market Data**: These endpoints do NOT require a user address
- **Frequency**: Safe to call frequently for real-time data feeds
- **Fallback**: `allMids` falls back to last trade price if order book is empty
- **Book Depth**: L2Book returns up to 20 levels per side (bids and asks)
- **Candle Limit**: Max 5000 historical candles per request; older data requires pagination
