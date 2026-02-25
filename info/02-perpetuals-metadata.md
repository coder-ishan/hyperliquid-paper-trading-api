# 2. PERPETUALS METADATA ENDPOINTS

## Overview
Perpetuals metadata endpoints provide information about available trading pairs, leverage limits, funding rates, and market context.

---

## 2.1 `meta`
**Description:** Perpetuals metadata — universe of assets and margin tables.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"meta"` | Yes |
| `dex` | `string` | No |

**Response Struct:**
```typescript
{
  universe: Array<{
    name: string,
    szDecimals: number,
    maxLeverage: number,
    marginTableId: number,
    onlyIsolated?: boolean,
    marginMode?: string,
    isDelisted?: boolean
  }>,
  marginTables: Array<[number, {
    description: string,
    marginTiers: Array<{
      lowerBound: string,
      maxLeverage: number
    }>
  }]>,
  collateralToken: number
}
```

**Example Request:**
```json
{
  "type": "meta"
}
```

**Example Response:**
```json
{
  "universe": [
    {
      "name": "BTC",
      "szDecimals": 5,
      "maxLeverage": 40,
      "marginTableId": 56
    },
    {
      "name": "ETH",
      "szDecimals": 4,
      "maxLeverage": 25,
      "marginTableId": 55
    }
  ],
  "marginTables": [
    [
      56,
      {
        "description": "tiered 40x",
        "marginTiers": [
          {
            "lowerBound": "0.0",
            "maxLeverage": 40
          },
          {
            "lowerBound": "150000000.0",
            "maxLeverage": 20
          }
        ]
      }
    ]
  ],
  "collateralToken": 0
}
```

---

## 2.2 `metaAndAssetCtxs`
**Description:** Full perpetuals metadata + real-time market context (mark price, funding, open interest, etc.).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"metaAndAssetCtxs"` | Yes |
| `dex` | `string` | No |

**Response Struct:**
```typescript
[
  <meta object>,
  Array<{
    dayNtlVlm: string,
    dayBaseVlm: string,
    funding: string,
    impactPxs: [string, string],
    markPx: string,
    midPx: string,
    openInterest: string,
    oraclePx: string,
    premium: string,
    prevDayPx: string
  }>
]
```

**Example Request:**
```json
{
  "type": "metaAndAssetCtxs"
}
```

**Example Response (truncated):**
```json
[
  {
    "universe": [ /* meta universe */ ],
    "marginTables": [ /* margin configs */ ],
    "collateralToken": 0
  },
  [
    {
      "dayNtlVlm": "1500000000.50",
      "dayBaseVlm": "1000000000.00",
      "funding": "0.00001",
      "impactPxs": ["42490.00", "42510.00"],
      "markPx": "42500.25",
      "midPx": "42500.00",
      "openInterest": "50000.0",
      "oraclePx": "42500.50",
      "premium": "0.00005",
      "prevDayPx": "42000.00"
    }
  ]
]
```

---

## 2.3 `allPerpMetas`
**Description:** All perpetuals metadata across ALL DEXs.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"allPerpMetas"` | Yes |

**Response:** Nested array — `metaAndAssetCtxs` repeated for each DEX.

**Example Request:**
```json
{
  "type": "allPerpMetas"
}
```

---

## 2.4 `perpDexs`
**Description:** Retrieve all perpetual DEXs.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"perpDexs"` | Yes |

**Response Struct:**
```typescript
Array<{
  name: string,
  fullName: string,
  deployer: string,
  oracleUpdater: string,
  feeRecipient: string,
  assetToStreamingOiCap: Record<string, string>,
  assetToFundingMultiplier: Record<string, string>
}>
```

**Example Request:**
```json
{
  "type": "perpDexs"
}
```

**Example Response:**
```json
[
  {
    "name": "hyperliquid",
    "fullName": "Hyperliquid Perpetuals",
    "deployer": "0x123...",
    "oracleUpdater": "0x456...",
    "feeRecipient": "0x789...",
    "assetToStreamingOiCap": {
      "BTC": "500000000",
      "ETH": "300000000"
    },
    "assetToFundingMultiplier": {
      "BTC": "1000",
      "ETH": "1000"
    }
  }
]
```

---

## 2.5 `perpDexLimits`
**Description:** Builder-deployed perp market limits.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"perpDexLimits"` | Yes |
| `dex` | `string` | Yes |

**Response Struct:**
```typescript
{
  totalOiCap: string,
  oiSzCapPerPerp: string,
  maxTransferNtl: string,
  coinToOiCap: Record<string, string>
}
```

**Example Request:**
```json
{
  "type": "perpDexLimits",
  "dex": "hyperliquid"
}
```

---

## 2.6 `perpDexStatus`
**Description:** Perp DEX status.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"perpDexStatus"` | Yes |
| `dex` | `string` | Yes |

**Response Struct:**
```typescript
{
  totalNetDeposit: string
}
```

**Example Request:**
```json
{
  "type": "perpDexStatus",
  "dex": "hyperliquid"
}
```

---

## 2.7 `perpDeployAuctionStatus`
**Description:** Current perp deployment auction info.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"perpDeployAuctionStatus"` | Yes |

**Response Struct:**
```typescript
{
  startTimeSeconds: number,
  durationSeconds: number,
  startGas: number,
  currentGas: number,
  endGas: number
}
```

**Example Request:**
```json
{
  "type": "perpDeployAuctionStatus"
}
```

---

## 2.8 `perpsAtOpenInterestCap`
**Description:** Perps that have reached their OI caps.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"perpsAtOpenInterestCap"` | Yes |
| `dex` | `string` | No |

**Response:** `Array<string>` — coin names at capacity.

**Example Request:**
```json
{
  "type": "perpsAtOpenInterestCap"
}
```

**Example Response:**
```json
["BTC", "ETH"]
```

---

## 2.9 `perpAnnotation`
**Description:** Annotation metadata for a perp (category, description).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"perpAnnotation"` | Yes |
| `coin` | `string` | Yes |

**Response Struct:**
```typescript
{
  category: string,
  description: string
}
```

**Example Request:**
```json
{
  "type": "perpAnnotation",
  "coin": "BTC"
}
```

**Example Response:**
```json
{
  "category": "Layer 1 Blockchain",
  "description": "Bitcoin - Leading cryptocurrency"
}
```

---

## 2.10 `perpCategories`
**Description:** Category tags for all perps.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"perpCategories"` | Yes |

**Response:** `Array<[string, string]>` — `[coin, category]` pairs.

**Example Request:**
```json
{
  "type": "perpCategories"
}
```

**Example Response:**
```json
[
  ["BTC", "Layer 1 Blockchain"],
  ["ETH", "Layer 1 Blockchain"],
  ["SOL", "Layer 1 Blockchain"],
  ["AAVE", "DeFi Protocol"]
]
```

---

## 2.11 `fundingHistory`
**Description:** Historical funding rates for a coin.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"fundingHistory"` | Yes |
| `coin` | `string` | Yes |
| `startTime` | `number` (ms) | Yes |
| `endTime` | `number` (ms) | No |

**Response Struct:**
```typescript
Array<{
  coin: string,
  fundingRate: string,
  premium: string,
  time: number
}>
```

**Example Request:**
```json
{
  "type": "fundingHistory",
  "coin": "BTC",
  "startTime": 1708000000000
}
```

**Example Response:**
```json
[
  {
    "coin": "BTC",
    "fundingRate": "0.00001",
    "premium": "0.00005",
    "time": 1708003600000
  },
  {
    "coin": "BTC",
    "fundingRate": "0.000008",
    "premium": "0.00004",
    "time": 1708007200000
  }
]
```

---

## 2.12 `predictedFundings`
**Description:** Predicted funding rates across venues.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"predictedFundings"` | Yes |

**Response:** `Array<[coin, Array<[venue, { fundingRate: string, nextFundingTime: number }]>]>`

**Example Request:**
```json
{
  "type": "predictedFundings"
}
```

**Example Response:**
```json
[
  [
    "BTC",
    [
      ["hyperliquid", { "fundingRate": "0.000012", "nextFundingTime": 1708014400000 }],
      ["binance", { "fundingRate": "0.000010", "nextFundingTime": 1708014400000 }]
    ]
  ],
  [
    "ETH",
    [
      ["hyperliquid", { "fundingRate": "0.000008", "nextFundingTime": 1708014400000 }]
    ]
  ]
]
```

---

## Usage Notes

- **DEX Parameter**: Optional `dex` parameter allows scoping to builder-deployed perpetual DEXes (HIP-3). Omit for main Hyperliquid perps.
- **Funding**: Historical funding rates are typically 8-hour intervals.
- **Margin Tables**: Tiered leverage allows higher leverage with smaller accounts.
- **Premium**: Premium = markPx - indexPx; positive = long funding.
