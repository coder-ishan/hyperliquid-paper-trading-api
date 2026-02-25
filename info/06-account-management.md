# 6. ACCOUNT MANAGEMENT ENDPOINTS

## Overview
Account management endpoints provide access to sub-accounts, authorized agents, multi-signature configurations, and account role information.

---

## 6.1 `subAccounts`
**Description:** Sub-accounts associated with a master account.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"subAccounts"` | Yes |
| `user` | `string` | Yes |

**Response Struct:**
```typescript
Array<{
  name: string,
  subAccountUser: string,
  master: string,
  clearinghouseState: {
    assetPositions: Array<object>,
    crossMaintenanceMarginUsed: string,
    crossMarginSummary: object,
    marginSummary: object,
    time: number,
    withdrawable: string
  },
  spotState: {
    balances: Array<object>
  }
}>
```

**Example Request:**
```json
{
  "type": "subAccounts",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
[
  {
    "name": "Trading Sub 1",
    "subAccountUser": "0x111111...",
    "master": "0x123abc456def789...",
    "clearinghouseState": {
      "assetPositions": [],
      "crossMaintenanceMarginUsed": "0",
      "crossMarginSummary": {
        "accountValue": "10000.00",
        "totalMarginUsed": "0",
        "totalNtlPos": "0",
        "totalRawUsd": "0"
      },
      "marginSummary": {
        "accountValue": "10000.00",
        "totalMarginUsed": "0",
        "totalNtlPos": "0",
        "totalRawUsd": "0"
      },
      "time": 1708123456789,
      "withdrawable": "10000.00"
    },
    "spotState": {
      "balances": []
    }
  },
  {
    "name": "Trading Sub 2",
    "subAccountUser": "0x222222...",
    "master": "0x123abc456def789...",
    "clearinghouseState": {
      "assetPositions": [ /* positions */ ],
      "crossMaintenanceMarginUsed": "500",
      "crossMarginSummary": {
        "accountValue": "50000.00",
        "totalMarginUsed": "5000.00",
        "totalNtlPos": "25000.00",
        "totalRawUsd": "25000.00"
      },
      "marginSummary": {
        "accountValue": "50000.00",
        "totalMarginUsed": "5000.00",
        "totalNtlPos": "25000.00",
        "totalRawUsd": "25000.00"
      },
      "time": 1708123456789,
      "withdrawable": "45000.00"
    },
    "spotState": {
      "balances": [ /* spot balances */ ]
    }
  }
]
```

---

## 6.2 `extraAgents`
**Description:** Authorized agents/delegated accounts for a user.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"extraAgents"` | Yes |
| `user` | `string` | Yes |

**Response:** Agent permission and access control details.

**Example Request:**
```json
{
  "type": "extraAgents",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
[
  {
    "agent": "0x333333...",
    "permissions": ["trade", "withdraw"],
    "approvalLevel": "standard"
  },
  {
    "agent": "0x444444...",
    "permissions": ["trade"],
    "approvalLevel": "limited"
  }
]
```

---

## 6.3 `userRole`
**Description:** User's role in the system (trader, vault leader, etc.).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"userRole"` | Yes |
| `user` | `string` | Yes |

**Response Struct:**
```typescript
{
  role: string,
  data?: object
}
```

**Role Values:** `trader`, `vault_leader`, `validator`, `market_maker`, `admin`, etc.

**Example Request:**
```json
{
  "type": "userRole",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
{
  "role": "vault_leader",
  "data": {
    "vaultCount": 2,
    "totalManagingAUM": "1500000.00"
  }
}
```

---

## 6.4 `userToMultiSigSigners`
**Description:** Multi-signature signers authorized for a user.

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"userToMultiSigSigners"` | Yes |
| `user` | `string` | Yes |

**Response:** Array of authorized multi-signature signer addresses.

**Example Request:**
```json
{
  "type": "userToMultiSigSigners",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
[
  {
    "signer": "0x555555...",
    "weight": 1,
    "approved": true
  },
  {
    "signer": "0x666666...",
    "weight": 1,
    "approved": true
  }
]
```

---

## 6.5 `userDexAbstraction`
**Description:** User's DEX abstraction configuration (cross-collateral setup).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"userDexAbstraction"` | Yes |
| `user` | `string` | Yes |

**Response:** `boolean | null` — `true` if enabled, `false` if disabled, `null` if not set.

**Example Request:**
```json
{
  "type": "userDexAbstraction",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
true
```

---

## 6.6 `userAbstraction`
**Description:** User's abstraction setting (account structure mode).

**Request Parameters:**
| Field | Type | Required |
|-------|------|----------|
| `type` | `"userAbstraction"` | Yes |
| `user` | `string` | Yes |

**Response:** `string` enum

**Abstraction Types:**
- `"unifiedAccount"` — Cross-collateral unified account
- `"portfolioMargin"` — Portfolio margin mode
- `"disabled"` — Abstraction disabled
- `"default"` — Default mode
- `"dexAbstraction"` — DEX abstraction enabled

**Example Request:**
```json
{
  "type": "userAbstraction",
  "user": "0x123abc456def789..."
}
```

**Example Response:**
```json
"unifiedAccount"
```

---

## Usage Notes

- **Sub-Accounts**: Useful for segregating trading strategies or managing multiple accounts under one master
- **Master Account**: Master address owns and controls all sub-accounts
- **Extra Agents**: Allow delegation of specific permissions without giving full control
- **Multi-Sig Signers**: Required signatures for sensitive operations; weights determine voting power
- **User Role**: Determines what features/endpoints are accessible
- **Abstraction Modes**: Different account structures with different collateral and leverage rules
