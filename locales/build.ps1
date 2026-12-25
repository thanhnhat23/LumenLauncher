function Get-LumenBuildMessage([string]$Message) {
    $messages = @{
        'npm ci failed' = @{ ja = 'npm ciに失敗しました。'
            ko = 'npm ci 실패'
            vi = 'Không thể npm ci.' }
        'Icon build failed' = @{ ja = 'アイコンの作成に失敗しました。'
            ko = '아이콘 생성 실패'
            vi = 'Không thể tạo biểu tượng.' }
        'Frontend build failed' = @{ ja = 'フロントエンドのビルドに失敗しました。'
            ko = '프런트엔드 빌드 실패'
            vi = 'Không thể build giao diện.' }
        'UI smoke test failed' = @{ ja = 'UI 動作テストに失敗しました。'
            ko = 'UI 실행 테스트 실패'
            vi = 'Không thể kiểm tra giao diện.' }
        'Rust tests failed' = @{ ja = 'Rust テストに失敗しました。'
            ko = 'Rust 테스트 실패'
            vi = 'Không thể kiểm thử Rust.' }
        'Build failed' = @{ ja = 'ビルドに失敗しました。'
            ko = '빌드 실패'
            vi = 'Không thể build.' }
        'Client build failed' = @{ ja = 'クライアントのビルドに失敗しました。'
            ko = '클라이언트 빌드 실패'
            vi = 'Không thể build client.' }
        'Rust compile failed' = @{ ja = 'Rust コンパイルに失敗しました。'
            ko = 'Rust 컴파일 실패'
            vi = 'Không thể biên dịch Rust.' }
        'Percentile test failed' = @{ ja = 'パーセンタイルテストに失敗しました。'
            ko = '백분위수 테스트 실패'
            vi = 'Không thể kiểm tra phân vị.' }
        'Native build failed' = @{ ja = 'ネイティブビルドに失敗しました。'
            ko = '네이티브 빌드 실패'
            vi = 'Không thể build thư viện native.' }
        'Java build failed' = @{ ja = 'Java ビルドに失敗しました。'
            ko = 'Java 빌드 실패'
            vi = 'Không thể build Java.' }
        'JAR build failed' = @{ ja = 'JAR 作成に失敗しました。'
            ko = 'JAR 생성 실패'
            vi = 'Không thể tạo JAR.' }
        'JNI test failed' = @{ ja = 'JNI テストに失敗しました。'
            ko = 'JNI 테스트 실패'
            vi = 'Không thể kiểm tra JNI.' }
        'Set JAVA_HOME or pass -JdkHome with the path to a JDK 25 installation.' = @{ ja = 'JAVA_HOME または -JdkHome で JDK 25 のパスを指定してください。'
            ko = 'JAVA_HOME 또는 -JdkHome에 JDK 25 경로를 지정하세요.'
            vi = 'Đặt JAVA_HOME hoặc truyền đường dẫn JDK 25 qua -JdkHome.' }
        'javac failed' = @{ ja = 'javacに失敗しました。'
            ko = 'javac 실패'
            vi = 'Không thể javac.' }
        'java failed' = @{ ja = 'javaに失敗しました。'
            ko = 'java 실패'
            vi = 'Không thể java.' }
    }
    if ($messages.ContainsKey($Message) -and $env:LUMEN_LANG -in 'ja','ko','vi') { return $messages[$Message][$env:LUMEN_LANG] }
    return $Message
}
