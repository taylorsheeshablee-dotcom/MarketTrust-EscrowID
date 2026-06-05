export type SellerRiskInput = {
  reputationScore: number;
  disputeCount: number;
  completedOrders: number;
  verificationAgeDays: number;
};

export function scoreSellerRisk(input: SellerRiskInput) {
  const disputePenalty = input.disputeCount * 12;
  const agePenalty = input.verificationAgeDays > 365 ? 8 : 0;
  const orderBonus = Math.min(20, Math.floor(input.completedOrders / 25));
  const score = Math.max(0, Math.min(100, input.reputationScore - disputePenalty - agePenalty + orderBonus));

  return {
    score,
    tier: score >= 85 ? "trusted" : score >= 65 ? "watchlist" : "high_risk",
    escrowRequired: score < 85,
    contractMethod: score < 65 ? "flag_seller" : "open_order",
    paidApi: "x402 seller risk lookup",
  };
}
