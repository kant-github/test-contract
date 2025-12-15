import * as anchor from "@coral-xyz/anchor";

module.exports = async function (provider: anchor.AnchorProvider) {
  // Configure client to use the provider
  anchor.setProvider(provider);

  console.log("Deploying escrow contract...");
  console.log("Provider wallet:", provider.wallet.publicKey.toBase58());
  console.log("Cluster:", provider.connection.rpcEndpoint);

  // The program is deployed automatically by Anchor
  // This script can be used for any post-deployment setup

  console.log("Deployment complete!");
};