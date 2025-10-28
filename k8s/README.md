# Kubernetes Deployment

Manifests for deploying MyGit to a Kind cluster with Cloudflare Tunnel.

## Structure

- `deployment.yaml` - Main application deployment
- `service.yaml` - Kubernetes service
- `pvc.yaml` - Persistent volume claim for repositories
- `configmap.yaml` - Configuration
- `secret.yaml.example` - Secret template (do not commit actual secrets)
- `cloudflare-tunnel.yaml` - Cloudflare Tunnel ingress

## Deployment

1. Create namespace:
```bash
kubectl create namespace mygit
```

2. Create secrets (copy from example and fill in values):
```bash
cp secret.yaml.example secret.yaml
# Edit secret.yaml with your values
kubectl apply -f secret.yaml
```

3. Apply manifests:
```bash
kubectl apply -f pvc.yaml
kubectl apply -f configmap.yaml
kubectl apply -f deployment.yaml
kubectl apply -f service.yaml
```

4. Configure Cloudflare Tunnel:
```bash
kubectl apply -f cloudflare-tunnel.yaml
```

## Accessing

Once deployed, access via your Cloudflare Tunnel URL (e.g., `https://git.yourdomain.com`)
