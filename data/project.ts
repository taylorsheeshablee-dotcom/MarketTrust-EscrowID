export type MvpRecord = { id: string; name: string; primary: string; region: string; status: string; amount: string; hash: string; fields: readonly string[] };
export type ProjectConfig = typeof project;
export const project = {
  "logo": {"mark":"ME","symbol":"verified","label":"Market escrow mark"},
  "title": "MarketTrust EscrowID",
  "product": "MarketTrust EscrowID",
  "subtitle": "Soroban seller identity, reputation, buyer escrow, dispute flags, and paid machine-readable risk API.",
  "impact": "Buyers and marketplaces can verify a seller before paying, reducing fake shops, counterfeit listings, and disappearing sellers.",
  "problem": "Online marketplace fraud grows because seller identity, reputation, and escrow outcomes can be deleted or faked across platforms.",
  "accent": "#4f46e5",
  "asset": "Escrow settlement can use PHPC or USDC through Stellar Asset Contracts.",
  "rail": "x402 paid seller-risk API for platforms, shopping agents, and fraud-screening bots.",
  "contract": "SellerIdentityEscrow",
  "users": ["Seller","Buyer","Marketplace operator","Dispute reviewer"],
  "metrics": [{"value":"QR","label":"seller badge proof"},{"value":"100%","label":"immutable reviews"},{"value":"24h","label":"escrow dispute target"}],
  "features": ["Verified seller profile with business evidence hash","Buyer-created escrow record for each order","Buyer release after delivery confirmation","Admin dispute and seller flagging","Agentic x402 risk lookup endpoint"],
  "workflow": [
    {"title":"Verify seller","body":"Marketplace operator checks business evidence and writes seller score on Soroban."},
    {"title":"Open escrow","body":"Buyer signs order escrow with amount and evidence hash before payment settlement."},
    {"title":"Release order","body":"Buyer releases escrow after delivery, creating immutable completion proof."},
    {"title":"Flag seller","body":"Reviewer increments dispute count and updates seller status when evidence is valid."}
  ],
  "records": [
    {"id":"ME-QC-4410","name":"Luna Gadgets","primary":"Electronics","region":"Quezon City","status":"Verified","amount":"94 risk score","hash":"090f4b9c2a7e1d6a0b3c8d9e2f5a1b7c0d3e4f6a8b9c1d2e3f4a5b6c7d8e9","fields":["Luna Gadgets","Electronics","Quezon City","94 risk score"]},
    {"id":"ME-CEB-9302","name":"Cebu Handcrafts","primary":"Home goods","region":"Cebu","status":"Verified","amount":"128 completed orders","hash":"091f4b9c2a7e1d6a0b3c8d9e2f5a1b7c0d3e4f6a8b9c1d2e3f4a5b6c7d8e9","fields":["Cebu Handcrafts","Home goods","Cebu","128 completed orders"]},
    {"id":"ME-MNL-5803","name":"Metro Sneaker Hub","primary":"Fashion","region":"Manila","status":"Flagged","amount":"Counterfeit review","hash":"092f4b9c2a7e1d6a0b3c8d9e2f5a1b7c0d3e4f6a8b9c1d2e3f4a5b6c7d8e9","fields":["Metro Sneaker Hub","Fashion","Manila","Counterfeit review"]}
  ],
  "action": {"submit":"Verify seller","field1":"Business hash","field2":"Seller wallet","field3":"Risk score","success":"Seller verification proof prepared."},
  "standards": ["SEP-0010 seller wallet authentication","SEP-0041 escrow token settlement","SEP-0048 seller registry interface","x402 exact payment for agent risk lookups","SAC-ready buyer escrow design"],
  "zk": "Seller can prove verified-business status without exposing full tax registration documents or owner PII.",
  "agentic": true
} as const;
