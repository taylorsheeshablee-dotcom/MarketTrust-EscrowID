import { NextResponse } from "next/server";
import { scoreSellerRisk } from "@/market-engine/seller-risk";

export async function POST(request: Request) {
  const body = await request.json().catch(() => ({}));
  return NextResponse.json({
    status: "scored",
    seller: scoreSellerRisk({
      reputationScore: Number(body.reputationScore || 88),
      disputeCount: Number(body.disputeCount || 1),
      completedOrders: Number(body.completedOrders || 128),
      verificationAgeDays: Number(body.verificationAgeDays || 90),
    }),
  });
}
