#!/bin/sh
set -eu
export AWS_ACCESS_KEY_ID="$S3_ACCESS_KEY_ID" AWS_SECRET_ACCESS_KEY="$S3_SECRET_ACCESS_KEY" AWS_DEFAULT_REGION="$S3_REGION"
s3() { aws --endpoint-url "$S3_ENDPOINT" s3api "$@"; }
for bucket in "$S3_PUBLIC_BUCKET" "$S3_PRIVATE_BUCKET"; do
  s3 head-bucket --bucket "$bucket" 2>/dev/null || s3 create-bucket --bucket "$bucket"
done
s3 put-bucket-policy --bucket "$S3_PUBLIC_BUCKET" --policy "{\"Version\":\"2012-10-17\",\"Statement\":[{\"Effect\":\"Allow\",\"Principal\":{\"AWS\":[\"*\"]},\"Action\":[\"s3:GetObject\"],\"Resource\":[\"arn:aws:s3:::$S3_PUBLIC_BUCKET/*\"]}]}"
echo buckets ready
