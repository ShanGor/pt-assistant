# Report
Run with
>`hey -m POST -T "text/plain" -d "hello world, what they fuk you are doing now? i have no idea ffmpeg -i input.mp4 -i output.mp3 -map 0:v -map 1:a -c:v copy -c:a aac output.mp4" -c 100 -n 1000000 -q 10000 http://localhost:3030/echo.size`

# Result
38k QPS.
```text
Summary:
  Total:        26.0924 secs
  Slowest:      0.3534 secs
  Fastest:      0.0001 secs
  Average:      0.0025 secs
  Requests/sec: 38325.3007

  Total data:   146000000 bytes
  Size/request: 146 bytes

Response time histogram:
  0.000 [1]     |
  0.035 [999895]        |■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■
  0.071 [4]     |
  0.106 [0]     |
  0.141 [0]     |
  0.177 [0]     |
  0.212 [0]     |
  0.247 [0]     |
  0.283 [0]     |
  0.318 [11]    |
  0.353 [89]    |


Latency distribution:
  10% in 0.0013 secs
  25% in 0.0017 secs
  50% in 0.0023 secs
  75% in 0.0030 secs
  90% in 0.0039 secs
  95% in 0.0046 secs
  99% in 0.0068 secs

Details (average, fastest, slowest):
  DNS+dialup:   0.0000 secs, 0.0001 secs, 0.3534 secs
  DNS-lookup:   0.0002 secs, 0.0000 secs, 0.0163 secs
  req write:    0.0000 secs, 0.0000 secs, 0.0139 secs
  resp wait:    0.0021 secs, 0.0001 secs, 0.0335 secs
  resp read:    0.0002 secs, 0.0000 secs, 0.0152 secs

Status code distribution:
  [200] 1000000 responses
```
